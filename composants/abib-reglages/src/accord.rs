// SPDX-License-Identifier: GPL-3.0-or-later
//! « Cette application veut utiliser la caméra » : la question du portail, posée par ABIB (ISO-004, 008, 009).
//!
//! Deux programmes. Le premier répond au portail sur le bus et ne montre rien. Il lance le second pour une seule
//! question, qui s'affiche par-dessus tout, puis s'arrête. Une question fermée, ratée ou muette vaut un refus.
use std::collections::HashMap;
use std::io::{Read, Write};
use std::path::PathBuf;
use std::process::Stdio;
use std::sync::Arc;
use std::sync::atomic::{AtomicU32, Ordering};
use std::time::Duration;

use abib_widgets::page::{Bouton, Controle, Ligne};
use abib_widgets::{Dire, Fenetre, Geste, Page, Suite};
use serde::{Deserialize, Serialize};
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::sync::{Mutex, Notify};
use zbus::{OwnedVariant, Variant};

abib_textes::textes!("accord");

const NOM: &str = "org.freedesktop.impl.portal.desktop.abib";
const CHEMIN: &str = "/org/freedesktop/portal/desktop";
/// Sans question pendant ce temps, le programme rend sa mémoire. Le bus le relancera.
const REPOS: Duration = Duration::from_secs(60);
/// Une application écrit ces textes : elle ne doit pas pouvoir noyer la question.
const LONGUEUR: usize = 160;
/// La question ou la réponse entière, en octets.
const ENTREE: u64 = 65_536;

#[derive(Clone, Debug, Default, PartialEq, Eq, Deserialize, Serialize)]
struct Question {
    /// L'identité que Flatpak garantit. Vide : un programme hors du bac.
    application: String,
    /// Ce qui est demandé, reconnu à l'icône que le portail envoie.
    icone: String,
    titre: String,
    raison: String,
    /// La suite de l'explication, quand il y en a une.
    corps: String,
    /// Tout ce que la réponse contiendra. Rien n'est rendu sans avoir été montré.
    choix: Vec<Propose>,
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Deserialize, Serialize)]
struct Propose {
    id: String,
    nom: String,
    /// Vide : oui ou non.
    valeurs: Vec<(String, String)>,
    valeur: String,
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Deserialize, Serialize)]
struct Dit {
    accorde: bool,
    choix: Vec<(String, String)>,
}

/// Une question qui en contient trop ne se lit plus : elle est refusée.
const PLUS_DE_CHOIX: usize = 8;

/// La forme fixée par le portail : l'identifiant, le nom, les valeurs, puis celle d'avance.
type Choix = Vec<(String, String, Vec<(String, String)>, String)>;

/// `None` : des choix illisibles ou trop nombreux. La question ne se pose pas.
fn proposer(recu: Choix) -> Option<Vec<Propose>> {
    let trop = |n: usize| n > PLUS_DE_CHOIX;
    if trop(recu.len()) || recu.iter().any(|(_, _, valeurs, _)| trop(valeurs.len())) {
        return None;
    }
    let un = |(id, nom, valeurs, valeur): (String, String, Vec<(String, String)>, String)| {
        let valeurs: Vec<_> = valeurs.into_iter().map(|(v, mot)| (v, court(&mot))).collect();
        // Une valeur d'avance que l'application n'a pas proposée ne se montre pas : le non, ou la première.
        let connue =
            if valeurs.is_empty() { valeur == "true" } else { valeurs.iter().any(|(v, _)| *v == valeur) };
        let sure = || valeurs.first().map_or_else(|| "false".to_owned(), |(v, _)| v.clone());
        let valeur = if connue { valeur } else { sure() };
        Propose { id, nom: court(&nom), valeurs, valeur }
    };
    Some(recu.into_iter().map(un).collect())
}

/// Ce que l'écran a rendu, seulement pour ce qui a été demandé, et avec une valeur proposée.
fn retenir(question: &Question, dit: Dit) -> Option<Vec<(String, String)>> {
    let bon = |p: &Propose, v: &str| {
        if p.valeurs.is_empty() {
            ["true", "false"].contains(&v)
        } else {
            p.valeurs.iter().any(|(x, _)| x == v)
        }
    };
    let justes = dit.choix.len() == question.choix.len()
        && question.choix.iter().zip(&dit.choix).all(|(p, (id, v))| p.id == *id && bon(p, v));
    (dit.accorde && justes).then_some(dit.choix)
}

/// Une ligne, sans signe caché qui retournerait la phrase, et pas trop longue.
fn court(texte: &str) -> String {
    let cache = |c: char| {
        c.is_control()
            || matches!(c, '\u{200b}'..='\u{200f}' | '\u{202a}'..='\u{202e}' | '\u{2066}'..='\u{2069}')
    };
    let propre: String = texte.chars().map(|c| if cache(c) { ' ' } else { c }).collect();
    let mots = propre.split_whitespace().collect::<Vec<_>>().join(" ");
    if mots.chars().count() <= LONGUEUR {
        return mots;
    }
    let debut: String = mots.chars().take(LONGUEUR).collect();
    format!("{}…", debut.trim_end())
}

/// `None` : une demande que nous ne connaissons pas. Les mots du portail prennent le relais.
fn genre(icone: &str) -> Option<&'static str> {
    Some(match icone {
        "camera-web-symbolic" => "camera",
        "find-location-symbolic" => "position",
        "applets-screenshooter-symbolic" => "capture",
        "preferences-desktop-wallpaper-symbolic" => "fond",
        // Le seul portail qui n'envoie pas d'icône.
        "" => "arriere",
        _ => return None,
    })
}

fn entree(application: &str) -> Option<String> {
    let sur = application.bytes().all(|b| b.is_ascii_alphanumeric() || b"-_.".contains(&b));
    if application.is_empty() || !sur {
        return None;
    }
    let maison =
        std::env::var_os("HOME").map(|m| PathBuf::from(m).join(".local/share/flatpak/exports/share"));
    let dossiers = [Some("/var/lib/flatpak/exports/share".into()), maison, Some("/usr/share".into())];
    dossiers
        .into_iter()
        .flatten()
        .find_map(|d| std::fs::read_to_string(d.join(format!("applications/{application}.desktop"))).ok())
}

/// Le nom que la personne connaît, dans sa langue.
fn nom_affiche(texte: &str, francais: bool) -> Option<String> {
    let principale = abib_machine::entree_principale(texte)?;
    let lire = |cle: &str| {
        let valeur = |l: &str| l.strip_prefix(cle)?.trim_start().strip_prefix('=').map(court);
        principale.lines().find_map(valeur).filter(|v| !v.is_empty())
    };
    francais.then(|| lire("Name[fr]")).flatten().or_else(|| lire("Name"))
}

struct Portail {
    /// Une question à la fois : deux voiles l'un sur l'autre cacheraient la première.
    une: Mutex<()>,
    posees: Arc<AtomicU32>,
    reveil: Arc<Notify>,
}

/// Le portail retire sa question quand l'application s'en va.
struct Retrait(Arc<Notify>);

#[zbus::interface(name = "org.freedesktop.impl.portal.Request")]
impl Retrait {
    fn close(&self) {
        self.0.notify_one();
    }
}

/// `None` : refusée, fermée ou ratée. Sinon, ce que la personne a laissé ou changé.
async fn poser(question: &Question) -> Option<Vec<(String, String)>> {
    let mut enfant = tokio::process::Command::new("/proc/self/exe")
        .arg("accord-question")
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .kill_on_drop(true)
        .spawn()
        .ok()?;
    let texte = serde_json::to_vec(question).ok()?;
    enfant.stdin.take()?.write_all(&texte).await.ok()?;
    let mut reponse = Vec::new();
    enfant.stdout.take()?.take(ENTREE).read_to_end(&mut reponse).await.ok()?;
    #[expect(clippy::let_underscore_must_use, reason = "sa réponse est déjà lue")]
    let _ = enfant.wait().await;
    retenir(question, serde_json::from_slice(&reponse).ok()?)
}

#[zbus::interface(name = "org.freedesktop.impl.portal.Access")]
impl Portail {
    #[allow(clippy::too_many_arguments, reason = "la forme fixée par le portail")]
    async fn access_dialog(
        &self,
        #[zbus(object_server)] objets: &zbus::ObjectServer,
        poignee: zbus::OwnedObjectPath,
        application: &str,
        _fenetre: &str,
        titre: &str,
        sous_titre: &str,
        corps: &str,
        options: HashMap<String, OwnedVariant>,
    ) -> (u32, HashMap<String, OwnedVariant>) {
        self.posees.fetch_add(1, Ordering::SeqCst);
        let retrait = Arc::new(Notify::new());
        #[expect(
            clippy::let_underscore_must_use,
            reason = "sans ce retrait, la question se ferme à la réponse"
        )]
        let _ = objets.at(&poignee, Retrait(retrait.clone())).await;
        let icone = options.get("icon").and_then(|v| <&str>::try_from(v).ok()).unwrap_or_default();
        let choix = match options.get("choices") {
            None => Some(Vec::new()),
            Some(v) => v.try_clone().ok().and_then(|v| Choix::try_from(v).ok()).and_then(proposer),
        };
        let question = Question {
            application: court(application),
            icone: court(icone),
            titre: court(titre),
            raison: court(sous_titre),
            corps: court(corps),
            choix: choix.clone().unwrap_or_default(),
        };
        let rendus = {
            let _seule = self.une.lock().await;
            tokio::select! {
                dit = poser(&question), if choix.is_some() => dit,
                () = retrait.notified() => None,
                // Des choix que l'on ne sait pas montrer : personne ne peut les accepter.
                () = std::future::ready(()), if choix.is_none() => None,
            }
        };
        #[expect(
            clippy::let_underscore_must_use,
            reason = "sans ce retrait, la question se ferme à la réponse"
        )]
        let _ = objets.remove::<Retrait, _>(&poignee).await;
        self.posees.fetch_sub(1, Ordering::SeqCst);
        self.reveil.notify_one();
        // 0 accorde, 1 refuse.
        let Some(rendus) = rendus else { return (1, HashMap::new()) };
        let rendus = OwnedVariant::try_from(Variant::from(rendus)).map(|v| ("choices".to_owned(), v));
        (0, rendus.into_iter().collect())
    }
}

/// Le programme du bus. Il s'arrête de lui-même quand plus personne ne demande rien.
pub(crate) fn servir() -> Result<(), Box<dyn std::error::Error>> {
    tokio::runtime::Builder::new_multi_thread().worker_threads(1).enable_all().build()?.block_on(async {
        let (posees, reveil) = (Arc::new(AtomicU32::new(0)), Arc::new(Notify::new()));
        let portail = Portail { une: Mutex::new(()), posees: posees.clone(), reveil: reveil.clone() };
        let _bus = zbus::connection::Builder::session()
            .method_timeout(std::time::Duration::from_secs(25))
            .serve_at(CHEMIN, portail)
            .name(NOM)
            .build()
            .await?;
        loop {
            let tranquille = tokio::time::timeout(REPOS, reveil.notified()).await.is_err();
            if tranquille && posees.load(Ordering::SeqCst) == 0 {
                return Ok(());
            }
        }
    })
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum Quoi {
    Refuser,
    Accorder,
    Choix(usize),
}

/// La question elle-même. Un seul écran, deux boutons, le refus tenu d'avance.
pub(crate) struct Accord {
    question: Question,
    nom: String,
}

impl Accord {
    fn phrase(&self) -> String {
        let nom = [("nom", self.nom.clone().into())];
        match genre(&self.question.icone) {
            Some(genre) => textes().dire(genre, &nom),
            None => self.question.titre.clone(),
        }
    }
}

impl Fenetre for Accord {
    type Quoi = Quoi;
    type Message = ();
    const ID: &'static str = "io.github.abib17drame.Abib.Accord";
    const PLEINE: bool = true;
    const VOILE: bool = true;

    fn ouvrir(dire: Dire<()>) -> Self {
        // Le premier geste tient le bouton du refus.
        dire.dire(());
        let mut texte = String::new();
        #[expect(clippy::let_underscore_must_use, reason = "une question coupée reste vide")]
        let _ = std::io::stdin().take(ENTREE).read_to_string(&mut texte);
        let question: Question = serde_json::from_str(&texte).unwrap_or_default();
        let francais = textes().langue == abib_textes::Langue::Francais;
        let connu = entree(&question.application).and_then(|t| nom_affiche(&t, francais));
        let nom = match connu {
            Some(nom) => nom,
            None if question.application.is_empty() => dire_mot("inconnu"),
            None => question.application.clone(),
        };
        Self { question, nom }
    }

    fn apparence(&self) -> abib_widgets::Apparence {
        let lue = |id| Some((id, crate::catalogue::definition(id)?.lire()?));
        crate::reglages::apparence(&crate::reglages::APPARENCE.into_iter().filter_map(lue).collect())
    }

    fn nom(&self) -> String {
        dire_mot("titre")
    }

    fn page(&self, page: &mut Page<Quoi>) {
        page.titre(&self.phrase());
        if genre(&self.question.icone) == Some("arriere") || genre(&self.question.icone).is_none() {
            for texte in [&self.question.raison, &self.question.corps].into_iter().filter(|t| !t.is_empty()) {
                page.texte(&textes().dire("raison", &[("texte", texte.clone().into())]));
            }
        }
        if self.question.application.is_empty() {
            page.texte(&dire_mot("hors-bac"));
        } else {
            page.note(&textes().dire("identite", &[("id", self.question.application.clone().into())]));
        }
        if !self.question.choix.is_empty() {
            page.section(&dire_mot("aussi"));
        }
        for (i, p) in self.question.choix.iter().enumerate() {
            let controle = if p.valeurs.is_empty() {
                let oui = p.valeur == "true";
                Controle::Bascule(oui, dire_mot(if oui { "oui" } else { "non" }))
            } else {
                let ici = p.valeurs.iter().position(|(v, _)| *v == p.valeur);
                Controle::Choix(p.valeurs.iter().map(|(_, mot)| mot.clone()).collect(), ici)
            };
            page.ligne(Ligne::nouvelle(p.nom.clone(), controle, Quoi::Choix(i)));
        }
        page.boutons([
            (dire_mot("refuser"), Bouton::Principal, Quoi::Refuser),
            (dire_mot("accorder"), Bouton::Simple, Quoi::Accorder),
        ]);
    }

    fn annonce(&self) -> String {
        self.phrase()
    }

    fn geste(&mut self, quoi: Quoi, geste: Geste) -> Suite<Quoi> {
        match (quoi, geste) {
            (Quoi::Choix(i), geste) => {
                let Some(p) = self.question.choix.get_mut(i) else { return Suite::Rien };
                match geste {
                    Geste::Toucher if p.valeurs.is_empty() => {
                        p.valeur = if p.valeur == "true" { "false" } else { "true" }.to_owned();
                    }
                    Geste::Choisir(n) => {
                        if let Some((v, _)) = p.valeurs.get(n) {
                            p.valeur.clone_from(v);
                        }
                    }
                    _ => {}
                }
                Suite::Rien
            }
            (quoi, Geste::Toucher) => {
                if quoi == Quoi::Accorder {
                    let choix =
                        self.question.choix.iter().map(|p| (p.id.clone(), p.valeur.clone())).collect();
                    if let Ok(dit) = serde_json::to_vec(&Dit { accorde: true, choix }) {
                        #[expect(
                            clippy::let_underscore_must_use,
                            reason = "une réponse perdue vaut un refus"
                        )]
                        let _ = std::io::stdout().write_all(&dit);
                    }
                }
                Suite::Fermer
            }
            _ => Suite::Rien,
        }
    }

    fn recevoir(&mut self, (): ()) -> Suite<Quoi> {
        Suite::Tenir(Quoi::Refuser)
    }
}

fn dire_mot(cle: &str) -> String {
    textes().dire(cle, &[])
}

#[cfg(test)]
mod essais {
    use super::*;

    #[test]
    fn le_nom_vient_de_l_entree_principale_et_dans_la_langue() {
        let texte = "[Desktop Entry]\nName=Files\nName[fr]=Fichiers\n[Desktop Action a]\nName=Piège\n";
        assert_eq!(nom_affiche(texte, true).as_deref(), Some("Fichiers"));
        assert_eq!(nom_affiche(texte, false).as_deref(), Some("Files"));
        assert_eq!(nom_affiche("[Desktop Action a]\nX=1\n[b]\nName=Piège", true), None);
    }

    #[test]
    fn une_application_ne_peut_ni_noyer_ni_retourner_la_question() {
        assert_eq!(court("a\nb\u{202e}c  d"), "a b c d");
        assert!(court(&"mot ".repeat(200)).chars().count() <= LONGUEUR + 1);
        assert_eq!(entree("../../etc/passwd"), None);
    }

    /// ISO-004 : ce qui part au portail a été montré, et reflète ce que la personne a changé.
    #[test]
    fn iso_004_les_choix_se_montrent_avant_d_etre_rendus() {
        let brut = |id: &str, valeurs: Vec<(String, String)>, valeur: &str| {
            (id.to_owned(), "Nom\u{202e}".to_owned(), valeurs, valeur.to_owned())
        };
        let deux = vec![("a".to_owned(), "Un".to_owned()), ("b".to_owned(), "Deux".to_owned())];
        let choix =
            proposer(vec![brut("demarrer", vec![], "true"), brut("lieu", deux.clone(), "b")]).unwrap();
        assert_eq!(
            (choix[0].nom.as_str(), choix[0].valeur.as_str(), choix[1].valeur.as_str()),
            ("Nom", "true", "b")
        );
        let question = Question { choix, ..Question::default() };
        let mut ecran = Accord { question: question.clone(), nom: "X".into() };
        ecran.geste(Quoi::Choix(0), Geste::Toucher);
        ecran.geste(Quoi::Choix(1), Geste::Choisir(0));
        let rendus: Vec<_> = ecran.question.choix.iter().map(|p| (p.id.clone(), p.valeur.clone())).collect();
        assert_eq!(rendus, [("demarrer".into(), "false".into()), ("lieu".into(), "a".into())]);
        let dit = |choix| Dit { accorde: true, choix };
        assert_eq!(retenir(&question, dit(rendus.clone())), Some(rendus));
        assert_eq!(retenir(&question, dit(vec![])), None, "un choix manquant");
        let faux = vec![("demarrer".into(), "true".into()), ("lieu".into(), "c".into())];
        assert_eq!(retenir(&question, dit(faux)), None, "une valeur jamais proposée");
        assert_eq!(proposer(vec![brut("x", deux, "inconnue")]).unwrap()[0].valeur, "a");
        assert_eq!(proposer(vec![brut("x", vec![], "true"); 9]), None, "trop de choix");
    }

    #[test]
    fn iso_004_chaque_demande_connue_a_sa_phrase() {
        for icone in [
            "camera-web-symbolic",
            "find-location-symbolic",
            "applets-screenshooter-symbolic",
            "preferences-desktop-wallpaper-symbolic",
            "",
        ] {
            let cle = genre(icone).unwrap();
            assert_ne!(textes().dire(cle, &[("nom", "X".into())]), cle);
        }
        assert_eq!(genre("autre"), None);
    }
}

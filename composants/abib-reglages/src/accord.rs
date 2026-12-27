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

use abib_widgets::page::Bouton;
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

#[derive(Clone, Debug, Default, PartialEq, Eq, Deserialize, Serialize)]
struct Question {
    /// L'identité que Flatpak garantit. Vide : un programme hors du bac.
    application: String,
    /// Ce qui est demandé, reconnu à l'icône que le portail envoie.
    icone: String,
    titre: String,
    raison: String,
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
    let principale = texte.split("\n[").next()?;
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

async fn poser(question: &Question) -> Option<bool> {
    let mut enfant = tokio::process::Command::new("/proc/self/exe")
        .arg("accord-question")
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .kill_on_drop(true)
        .spawn()
        .ok()?;
    let texte = serde_json::to_vec(question).ok()?;
    enfant.stdin.take()?.write_all(&texte).await.ok()?;
    let mut reponse = String::new();
    enfant.stdout.take()?.take(16).read_to_string(&mut reponse).await.ok()?;
    let _ = enfant.wait().await;
    Some(reponse.trim() == "oui")
}

/// Ce que l'application a proposé d'avance dans la question : rendu tel quel.
type Choix = Vec<(String, String, Vec<(String, String)>, String)>;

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
        _corps: &str,
        options: HashMap<String, OwnedVariant>,
    ) -> (u32, HashMap<String, OwnedVariant>) {
        self.posees.fetch_add(1, Ordering::SeqCst);
        let retrait = Arc::new(Notify::new());
        let _ = objets.at(&poignee, Retrait(retrait.clone())).await;
        let icone = options.get("icon").and_then(|v| <&str>::try_from(v).ok()).unwrap_or_default();
        let question = Question {
            application: court(application),
            icone: court(icone),
            titre: court(titre),
            raison: court(sous_titre),
        };
        let accorde = {
            let _seule = self.une.lock().await;
            tokio::select! {
                dit = poser(&question) => dit.unwrap_or(false),
                () = retrait.notified() => false,
            }
        };
        let _ = objets.remove::<Retrait, _>(&poignee).await;
        self.posees.fetch_sub(1, Ordering::SeqCst);
        self.reveil.notify_one();
        let choix = options.get("choices").and_then(|v| Choix::try_from(v.try_clone().ok()?).ok());
        let rendus: Vec<(String, String)> =
            choix.unwrap_or_default().into_iter().map(|(id, _, _, valeur)| (id, valeur)).collect();
        let rendus = OwnedVariant::try_from(Variant::from(rendus)).map(|v| ("choices".to_owned(), v));
        // 0 accorde, 1 refuse.
        (u32::from(!accorde), rendus.into_iter().collect())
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
        let _ = std::io::stdin().take(16_384).read_to_string(&mut texte);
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
        crate::reglages::apparence(
            &["nuit", "contraste", "calme", "texte"].into_iter().filter_map(lue).collect(),
        )
    }

    fn nom(&self) -> String {
        dire_mot("titre")
    }

    fn page(&self, page: &mut Page<Quoi>) {
        page.titre(&self.phrase());
        if genre(&self.question.icone) == Some("arriere") || genre(&self.question.icone).is_none() {
            page.texte(&textes().dire("raison", &[("texte", self.question.raison.clone().into())]));
        }
        if self.question.application.is_empty() {
            page.texte(&dire_mot("hors-bac"));
        } else {
            page.note(&textes().dire("identite", &[("id", self.question.application.clone().into())]));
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
        if geste == Geste::Toucher {
            if quoi == Quoi::Accorder {
                let _ = std::io::stdout().write_all(b"oui");
            }
            return Suite::Fermer;
        }
        Suite::Rien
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

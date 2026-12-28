// SPDX-License-Identifier: GPL-3.0-or-later
//! Voir la feuille avant de la gâcher, puis l'imprimer (IMP-006).
use std::fs::File;
use std::io;
use std::os::fd::AsRawFd;
use std::os::unix::fs::OpenOptionsExt;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::Arc;

use abib_widgets::page::{Bouton, Controle, Ligne};
use abib_widgets::{Apparence, Dire, Fenetre, Geste, Page, Points, Suite};

use crate::apercu;
use crate::feuille::{Pose, composer};
use crate::reglages::{ambiance, apparence};
use crate::{impression, ipp};

abib_textes::textes!("imprimer");

const PAR: [u32; 3] = [1, 2, 4];
const FACES: [&str; 3] = ["recto", "livre", "bloc"];
const COPIES: u32 = 30;
/// Ce que laissent la plupart des imprimantes à jet d'encre, en centièmes de millimètre : un sixième de pouce.
const MARGES: [u32; 4] = [423; 4];
/// 216 sur 279 millimètres, en dixièmes.
const LETTER: (u32, u32) = (2159, 2794);

fn dire(cle: &str) -> String {
    textes().dire(cle, &[])
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Quoi {
    Avant,
    Apres,
    Imprimante,
    Copies,
    Faces,
    Par,
    Reelle,
    Imprimer,
    Fermer,
}

/// Ce que l'imprimante dit d'elle. `None` : elle n'a rien dit.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(crate) struct Capacites {
    marges: Option<[u32; 4]>,
    verso: Option<bool>,
}

#[derive(Clone, Debug)]
pub(crate) struct Vue {
    /// Pages du document. Zéro : une photo.
    total: u32,
    /// La première page dessinée, en dixièmes de millimètre.
    page: (u32, u32),
    taille: (u32, u32),
    points: Points,
    coupee: bool,
}

#[derive(Clone, Debug)]
pub(crate) enum Message {
    /// Le document copié, ou s'il manque de place. `Err(false)` : il ne s'ouvre pas.
    Copie(Result<Arc<File>, bool>),
    /// Les noms et les identités, le rang de celle d'habitude, et si le service d'impression répond.
    Imprimantes(Vec<(String, Option<String>)>, Option<usize>, bool),
    Capacites(String, Capacites),
    /// Le numéro de la demande, puis ce qu'elle a donné.
    Vue(u32, Option<Vue>),
    /// Rien, ou la clé de ce qui l'a empêché.
    Parti(Result<(), &'static str>),
}

pub(crate) struct Imprimer {
    voix: Dire<Message>,
    apparence: Apparence,
    fichier: PathBuf,
    /// Ce qui se voit et ce qui s'imprime. Le fichier d'origine peut changer entre les deux.
    copie: Option<Arc<File>>,
    copie_ratee: bool,
    imprimantes: Vec<(String, Option<String>)>,
    cherchees: bool,
    /// `None` : à choisir. Une inconnue ne se choisit jamais toute seule (IMP-007).
    ici: Option<usize>,
    capacites: Capacites,
    copies: u32,
    faces: usize,
    par: usize,
    reelle: bool,
    feuille: u32,
    demande: u32,
    vue: Option<Vue>,
    illisible: bool,
    parti: bool,
    /// Un envoi est en route : un second appui imprimerait deux fois.
    envoi: bool,
    /// La personne a fermé pendant l'envoi : la fenêtre part avec lui, pas avant.
    ferme: bool,
    /// Le service d'impression répond.
    service: bool,
    mot: String,
}

/// L'imprimante d'il y a un instant est-elle celle d'aujourd'hui ? Absente, elle n'est pas une autre (IMP-007).
fn toujours(avant: Option<&str>, maintenant: Option<&str>) -> Result<(), &'static str> {
    match (avant, maintenant) {
        (a, m) if a == m => Ok(()),
        (Some(_), None) => Err("absente"),
        _ => Err("changee"),
    }
}

/// Un double sans nom, que personne d'autre ne peut ouvrir ni changer. Il disparaît avec la fenêtre.
fn copier(fichier: &Path, cache: &Path) -> Result<File, bool> {
    // Un tuyau ou une prise bloquerait la lecture.
    if !std::fs::metadata(fichier).is_ok_and(|m| m.is_file()) {
        return Err(false);
    }
    #[expect(clippy::map_err_ignore, reason = "faux dit déjà : ce fichier ne se lit pas")]
    let mut source = File::open(fichier).map_err(|_| false)?;
    let mut doubler = || -> io::Result<File> {
        let nom = cache.join(format!("abib-imprimer-{}", std::process::id()));
        let mut options = File::options();
        let mut copie = options.read(true).write(true).create_new(true).mode(0o600).open(&nom)?;
        // Effacé avant d'être rempli : une coupure ne laisse rien du document.
        std::fs::remove_file(&nom)?;
        io::copy(&mut source, &mut copie)?;
        Ok(copie)
    };
    doubler().map_err(|e| {
        eprintln!("impression : copie : {e}");
        true
    })
}

/// La copie, rouverte depuis son début à chaque lecture.
fn chemin(copie: &File) -> PathBuf {
    PathBuf::from(format!("/proc/self/fd/{}", copie.as_raw_fd()))
}

/// La plus grande marge annoncée : « sans bord » n'est pas ce que CUPS choisit seul.
fn capacites(g: &ipp::Groupe) -> Capacites {
    let marge = |cote: &str| {
        let valeurs = g.get(&format!("media-{cote}-margin-supported"))?;
        valeurs.iter().filter_map(|v| v.parse::<u32>().ok()).max()
    };
    let quatre = [marge("top"), marge("right"), marge("bottom"), marge("left")];
    Capacites {
        marges: match quatre {
            [Some(h), Some(d), Some(b), Some(g)] => Some([h, d, b, g]),
            _ => None,
        },
        verso: g.get("sides-supported").map(|v| v.iter().any(|m| m.starts_with("two-sided"))),
    }
}

/// Les mots de CUPS. Un livre tourne par son côté gauche, un bloc par le haut : le nom du côté dépend du sens de la
/// feuille.
fn ordre(nom: &str, copies: u32, faces: usize, par: u32, reelle: bool, couchee: bool) -> Vec<String> {
    let cote = match (faces, couchee) {
        (0, _) => "one-sided",
        (1, false) | (2, true) => "two-sided-long-edge",
        _ => "two-sided-short-edge",
    };
    let taille = if reelle && par == 1 { "none" } else { "fit" };
    let mut mots = vec!["-d".to_owned(), nom.to_owned(), "-n".to_owned(), copies.to_string()];
    for option in [
        "media=A4".to_owned(),
        format!("sides={cote}"),
        format!("number-up={par}"),
        format!("print-scaling={taille}"),
    ] {
        mots.extend(["-o".to_owned(), option]);
    }
    mots
}

/// Un format américain se dit, puisque la feuille est en A4 (IMP-005).
fn letter(vue: &Vue) -> bool {
    let (l, h) = (vue.page.0.min(vue.page.1), vue.page.0.max(vue.page.1));
    vue.total > 0 && l.abs_diff(LETTER.0) < 20 && h.abs_diff(LETTER.1) < 20
}

impl Imprimer {
    fn choisie(&self) -> Option<&(String, Option<String>)> {
        self.imprimantes.get(self.ici?)
    }

    fn chercher(voix: &Dire<Message>) {
        let voix = voix.clone();
        std::thread::spawn(move || {
            let (toutes, ici) = impression::presentes();
            let service = std::os::unix::net::UnixStream::connect("/run/cups/cups.sock").is_ok();
            voix.dire(Message::Imprimantes(toutes, ici, service));
        });
    }

    fn pose(&self) -> Pose {
        Pose {
            par: PAR.get(self.par).copied().unwrap_or(1),
            verso: self.faces > 0,
            reelle: self.reelle,
            marges: self.capacites.marges.unwrap_or(MARGES),
        }
    }

    fn total(&self) -> u32 {
        self.vue.as_ref().map_or(0, |v| v.total)
    }

    fn par_feuille(&self) -> u32 {
        let pose = self.pose();
        pose.par * if pose.verso { 2 } else { 1 }
    }

    fn feuilles(&self) -> u32 {
        self.total().div_ceil(self.par_feuille()).max(1)
    }

    fn dessiner(&mut self) {
        self.feuille = self.feuille.min(self.feuilles() - 1);
        self.demande += 1;
        let Some(copie) = self.copie.clone() else { return };
        let (voix, demande, pose) = (self.voix.clone(), self.demande, self.pose());
        let de = self.feuille * self.par_feuille() + 1;
        let a = de + self.par_feuille() - 1;
        std::thread::spawn(move || {
            let fichier = chemin(&copie);
            let lu = apercu::pages(&fichier, de, a).or_else(|| apercu::photo(&fichier).map(|p| (0, vec![p])));
            voix.dire(Message::Vue(
                demande,
                lu.and_then(|(total, pages)| {
                    let f = composer(&pages, pose);
                    let points = Points::from_rgba(f.taille.0, f.taille.1, f.points);
                    Some(Vue {
                        total,
                        page: pages.first()?.taille,
                        taille: f.taille,
                        points,
                        coupee: f.coupee,
                    })
                }),
            ));
        });
    }

    fn demander_capacites(&self) {
        let Some((nom, _)) = self.choisie().cloned() else { return };
        let voix = self.voix.clone();
        std::thread::spawn(move || {
            let voulus = [
                "sides-supported",
                "media-top-margin-supported",
                "media-right-margin-supported",
                "media-bottom-margin-supported",
                "media-left-margin-supported",
            ];
            let lu = ipp::imprimante(&nom, &voulus).map(|g| capacites(&g)).unwrap_or_default();
            voix.dire(Message::Capacites(nom, lu));
        });
    }

    fn envoyer(&mut self) {
        let Some(copie) = self.copie.clone() else { return };
        let Some((nom, qui)) = self.choisie().filter(|(n, _)| !n.starts_with('-')).cloned() else { return };
        let pose = self.pose();
        let couchee = pose.couchee(self.vue.as_ref().is_some_and(|v| v.page.0 > v.page.1));
        let mut mots = ordre(&nom, self.copies, self.faces, pose.par, self.reelle, couchee);
        // Le nom que montre la file d'attente. Le document, lui, entre par un tuyau.
        let titre = self.fichier.file_name().unwrap_or_default().to_string_lossy().into_owned();
        mots.extend(["-t".to_owned(), titre]);
        let voix = self.voix.clone();
        self.envoi = true;
        std::thread::spawn(move || {
            let envoyer = || {
                // Entre le choix et l'appui, le réseau a pu changer, et l'imprimante avec lui.
                toujours(qui.as_deref(), impression::connue(&nom).as_deref())?;
                let entree = File::open(chemin(&copie)).map_err(crate::perdu("copie à imprimer", "refus"))?;
                let mut lp = Command::new("/usr/bin/lp");
                lp.args(mots).stdin(entree);
                impression::cups(lp, &[]).map(drop).map_err(|e| {
                    eprintln!("impression : {e}");
                    "refus"
                })
            };
            voix.dire(Message::Parti(envoyer()));
        });
    }

    /// « Recto : pages 1 et 2. Verso : page 3. »
    fn legende(&self) -> String {
        let t = textes();
        let pose = self.pose();
        let face = |cle: &str, de: u32| {
            let a = (de + pose.par - 1).min(self.total().max(1));
            if de > a {
                return t.dire("face-vide", &[("face", dire(cle).into())]);
            }
            let mots = [("face", dire(cle).into()), ("de", de.into()), ("a", a.into())];
            t.dire(if de == a { "face-une" } else { "face-plusieurs" }, &mots)
        };
        let de = self.feuille * self.par_feuille() + 1;
        let recto = face("face-recto", de);
        if pose.verso { format!("{recto} {}", face("face-verso", de + pose.par)) } else { recto }
    }

    fn reglages(&self, page: &mut Page<Quoi>) {
        let choix = |mots: Vec<String>, ici| Controle::Choix(mots, Some(ici));
        let noms = self.imprimantes.iter().map(|(n, _)| n.replace('_', " ")).collect();
        if self.imprimantes.is_empty() {
            page.erreur(&dire(if self.cherchees { "sans-imprimante" } else { "cherche" }));
        } else {
            page.ligne(Ligne::nouvelle(
                dire("imprimante"),
                Controle::Choix(noms, self.ici),
                Quoi::Imprimante,
            ));
        }
        let copies = (1..=COPIES).map(|n| n.to_string()).collect();
        let ici = usize::try_from(self.copies.saturating_sub(1)).unwrap_or(0);
        page.ligne(Ligne::nouvelle(dire("copies"), choix(copies, ici), Quoi::Copies));
        let faces = FACES.iter().map(|f| dire(f)).collect();
        let mut faces = Ligne::nouvelle(dire("faces"), choix(faces, self.faces), Quoi::Faces);
        faces.eteint = (self.capacites.verso == Some(false)).then(|| dire("sans-verso"));
        page.ligne(faces);
        if self.total() > 0 {
            let par = PAR.iter().map(u32::to_string).collect();
            page.ligne(Ligne::nouvelle(dire("par"), choix(par, self.par), Quoi::Par));
            let etat = dire(if self.reelle { "oui" } else { "non" });
            let mut reelle =
                Ligne::nouvelle(dire("reelle"), Controle::Bascule(self.reelle, etat), Quoi::Reelle);
            reelle.eteint = (self.par > 0).then(|| dire("reelle-seule"));
            page.ligne(reelle);
        }
    }
}

impl Fenetre for Imprimer {
    type Quoi = Quoi;
    type Message = Message;
    const ID: &'static str = "io.github.abib17drame.Abib.Reglages";
    const TAILLE: (f64, f64) = (720.0, 860.0);

    fn ouvrir(voix: Dire<Message>) -> Self {
        let fichier =
            std::env::args_os().nth(2).and_then(|f| std::path::absolute(f).ok()).unwrap_or_default();
        let lues = crate::reglages::APPARENCE.into_iter();
        let lues = lues.filter_map(|id| Some((id, crate::catalogue::definition(id)?.lire()?))).collect();
        Self::chercher(&voix);
        let (dit, source) = (voix.clone(), fichier.clone());
        std::thread::spawn(move || {
            let cache = std::env::var_os("XDG_CACHE_HOME").map(PathBuf::from).unwrap_or_else(|| {
                PathBuf::from(std::env::var_os("HOME").unwrap_or_default()).join(".cache")
            });
            #[expect(clippy::let_underscore_must_use, reason = "la copie, juste après, dira la panne")]
            let _ = std::fs::create_dir_all(&cache);
            dit.dire(Message::Copie(copier(&source, &cache).map(Arc::new)));
        });
        Self {
            voix,
            apparence: apparence(&lues),
            fichier,
            copie: None,
            copie_ratee: false,
            imprimantes: Vec::new(),
            cherchees: false,
            ici: None,
            capacites: Capacites::default(),
            copies: 1,
            faces: 0,
            par: 0,
            reelle: false,
            feuille: 0,
            demande: 0,
            vue: None,
            illisible: false,
            parti: false,
            envoi: false,
            ferme: false,
            service: true,
            mot: String::new(),
        }
    }

    fn nom(&self) -> String {
        dire("titre")
    }

    fn apparence(&self) -> Apparence {
        self.apparence
    }

    fn nuit(&mut self, sombre: bool) {
        self.apparence.ambiance = ambiance(sombre);
    }

    fn lieu(&self) -> usize {
        usize::from(self.parti) + 2 * usize::from(self.illisible || self.copie_ratee)
    }

    fn page(&self, page: &mut Page<Quoi>) {
        let t = textes();
        let nom = self.fichier.file_name().unwrap_or_default().to_string_lossy();
        page.tete(&dire(if self.parti { "parti-titre" } else { "titre" }), &nom);
        if self.copie_ratee {
            page.erreur(&dire("copie-ratee"));
            return page.boutons([(dire("fermer"), Bouton::Principal, Quoi::Fermer)]);
        }
        if self.illisible {
            page.texte(&dire("illisible"));
            page.note(&dire("illisible-faire"));
            return page.boutons([(dire("fermer"), Bouton::Principal, Quoi::Fermer)]);
        }
        if self.parti {
            page.texte(&dire("parti"));
            return page.boutons([(dire("fermer"), Bouton::Principal, Quoi::Fermer)]);
        }
        let Some(vue) = &self.vue else {
            page.progres(None, &dire("lecture"));
            return page.note(&dire("lecture"));
        };
        let feuilles = self.feuilles();
        let ou = t.dire("feuille", &[("n", (self.feuille + 1).into()), ("sur", feuilles.into())]);
        let legende = format!("{ou} {}", self.legende());
        page.image(260.0, vue.taille, &vue.points, &legende);
        page.note(&legende);
        if feuilles > 1 {
            page.boutons([
                (dire("avant"), Bouton::Simple, Quoi::Avant),
                (dire("apres"), Bouton::Simple, Quoi::Apres),
            ]);
            if self.feuille == 0 {
                page.eteindre_quoi(&Quoi::Avant, &dire("premiere"));
            }
            if self.feuille + 1 == feuilles {
                page.eteindre_quoi(&Quoi::Apres, &dire("derniere"));
            }
        }
        if vue.coupee {
            page.erreur(&dire("coupee"));
        }
        if letter(vue) && !self.reelle {
            page.note(&dire("letter"));
        }
        if self.reelle && self.capacites.marges.is_none() {
            page.note(&dire("marges-supposees"));
        }
        self.reglages(page);
        if !self.mot.is_empty() {
            page.erreur(&self.mot);
        }
        page.boutons([
            (dire("imprimer"), Bouton::Principal, Quoi::Imprimer),
            (dire("fermer"), Bouton::Lien, Quoi::Fermer),
        ]);
        if self.imprimantes.is_empty() {
            let cause = if self.service { "sans-imprimante" } else { "service-arrete" };
            page.eteindre_quoi(&Quoi::Imprimer, &dire(cause));
        } else if self.ici.is_none() {
            page.eteindre_quoi(&Quoi::Imprimer, &dire("a-choisir"));
        } else if self.envoi {
            page.eteindre_quoi(&Quoi::Imprimer, &dire("envoi"));
        }
    }

    fn annonce(&self) -> String {
        if self.vue.as_ref().is_some_and(|v| v.coupee) { dire("coupee") } else { self.mot.clone() }
    }

    fn geste(&mut self, quoi: Quoi, geste: Geste) -> Suite<Quoi> {
        self.mot.clear();
        match (quoi, geste) {
            (Quoi::Avant, Geste::Toucher) => self.feuille = self.feuille.saturating_sub(1),
            (Quoi::Apres, Geste::Toucher) => self.feuille += 1,
            (Quoi::Imprimante, Geste::Choisir(i)) => {
                (self.ici, self.capacites) = (Some(i), Capacites::default());
                self.demander_capacites();
            }
            (Quoi::Copies, Geste::Choisir(i)) => {
                self.copies = u32::try_from(i + 1).unwrap_or(1).min(COPIES);
                return Suite::Rien;
            }
            (Quoi::Faces, Geste::Choisir(i)) => self.faces = i,
            (Quoi::Par, Geste::Choisir(i)) => (self.par, self.feuille) = (i, 0),
            (Quoi::Reelle, Geste::Toucher) => self.reelle = !self.reelle,
            (Quoi::Imprimer, Geste::Toucher) => {
                if !self.envoi {
                    self.envoyer();
                }
                return Suite::Rien;
            }
            (Quoi::Fermer, Geste::Toucher) => return Suite::Fermer,
            _ => return Suite::Rien,
        }
        self.dessiner();
        Suite::Rien
    }

    fn recevoir(&mut self, message: Message) -> Suite<Quoi> {
        match message {
            Message::Copie(Ok(copie)) => {
                self.copie = Some(copie);
                self.dessiner();
            }
            Message::Copie(Err(place)) => (self.copie_ratee, self.illisible) = (place, !place),
            Message::Imprimantes(toutes, ici, service) => {
                self.service = service;
                self.cherchees = true;
                self.ici = ici;
                self.imprimantes = toutes;
                self.demander_capacites();
            }
            Message::Capacites(nom, lues) if self.choisie().is_some_and(|(n, _)| *n == nom) => {
                if lues.verso == Some(false) {
                    self.faces = 0;
                }
                let change = lues != self.capacites;
                self.capacites = lues;
                if change {
                    self.dessiner();
                }
            }
            Message::Capacites(..) => {}
            Message::Vue(demande, lu) if demande == self.demande => match lu {
                None => self.illisible = true,
                vue => self.vue = vue,
            },
            Message::Vue(..) => {}
            Message::Parti(issue) => {
                self.envoi = false;
                let ferme = std::mem::take(&mut self.ferme);
                self.parti = issue.is_ok();
                if self.parti && ferme {
                    return Suite::Fermer;
                }
                let Err(cause) = issue else { return Suite::Tenir(Quoi::Fermer) };
                self.mot = dire(cause);
                if cause == "changee" {
                    // Relue, elle ne se choisit seule que si c'est bien celle d'habitude.
                    self.ici = None;
                    Self::chercher(&self.voix);
                    return Suite::Tenir(Quoi::Imprimante);
                }
                return Suite::Tenir(Quoi::Imprimer);
            }
        }
        Suite::Rien
    }

    /// Partir avant la fin de l'envoi le perdrait sans un mot.
    fn fermer(&mut self) -> bool {
        self.ferme = self.envoi;
        if self.envoi {
            self.mot = dire("fin-envoi");
        }
        !self.envoi
    }
}

#[cfg(test)]
mod essais {
    use std::os::unix::fs::MetadataExt;

    use super::*;

    #[test]
    fn imp_007_une_imprimante_absente_n_est_pas_une_autre() {
        assert_eq!(toujours(Some("a"), Some("a")), Ok(()));
        assert_eq!(toujours(Some("a"), Some("b")), Err("changee"));
        assert_eq!(toujours(Some("a"), None), Err("absente"));
        assert_eq!(toujours(None, Some("b")), Err("changee"));
    }

    #[test]
    fn imp_007_fermer_pendant_l_envoi_attend_sa_fin() {
        let mut f = Imprimer::ouvrir(Dire::nouvelle(|_| {}));
        assert!(f.fermer());
        f.envoi = true;
        assert!(!f.fermer() && !f.mot.is_empty());
        assert_eq!(f.recevoir(Message::Parti(Ok(()))), Suite::Fermer);
        // Un refus reste à l'écran.
        (f.envoi, f.parti) = (true, false);
        assert!(!f.fermer());
        assert_ne!(f.recevoir(Message::Parti(Err("refus"))), Suite::Fermer);
        assert!(f.fermer());
    }

    #[test]
    fn imp_006_le_verso_suit_le_sens_de_la_feuille() {
        let mots = |faces, couchee| ordre("Canon", 2, faces, 1, true, couchee).join(" ");
        assert_eq!(
            mots(0, false),
            "-d Canon -n 2 -o media=A4 -o sides=one-sided -o number-up=1 -o print-scaling=none"
        );
        assert!(
            mots(1, false).contains("two-sided-long-edge") && mots(1, true).contains("two-sided-short-edge")
        );
        assert!(
            mots(2, false).contains("two-sided-short-edge") && mots(2, true).contains("two-sided-long-edge")
        );
        assert!(ordre("Canon", 1, 0, 2, true, true).contains(&"print-scaling=fit".to_owned()));
    }

    /// Ce qui s'imprime est ce qui a été montré, même si le fichier change entre les deux (IMP-006).
    #[test]
    fn imp_006_le_document_montre_est_celui_qui_part() {
        let ici = std::env::temp_dir().join(format!("abib-copie-{}", std::process::id()));
        std::fs::create_dir_all(&ici).unwrap();
        let fichier = ici.join("lettre.pdf");
        std::fs::write(&fichier, "avant").unwrap();
        let copie = copier(&fichier, &ici).unwrap();
        std::fs::write(&fichier, "après").unwrap();
        for _ in 0..2 {
            assert_eq!(std::fs::read_to_string(chemin(&copie)).unwrap(), "avant");
        }
        assert_eq!(copie.metadata().unwrap().nlink(), 0, "sans nom, donc sans trace");
        assert_eq!(std::fs::read_dir(&ici).unwrap().count(), 1);
        assert_eq!(copier(&ici, &ici).err(), Some(false), "un dossier");
        assert_eq!(copier(&fichier, &ici.join("absent")).err(), Some(true));
        std::fs::remove_dir_all(ici).unwrap();
    }

    #[test]
    fn imp_006_les_marges_viennent_de_l_imprimante() {
        let mut g = ipp::Groupe::new();
        assert_eq!(capacites(&g), Capacites::default());
        for cote in ["top", "right", "bottom", "left"] {
            g.insert(format!("media-{cote}-margin-supported"), vec!["0".into(), "300".into()]);
        }
        g.insert("sides-supported".into(), vec!["one-sided".into()]);
        assert_eq!(capacites(&g), Capacites { marges: Some([300; 4]), verso: Some(false) });
    }
}

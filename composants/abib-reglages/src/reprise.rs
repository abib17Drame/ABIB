// SPDX-License-Identifier: GPL-3.0-or-later
//! Reprendre les fichiers d'un ancien ordinateur (MIG), dans « Stockage et Fil ». L'ancien disque reste en lecture seule.
use std::path::PathBuf;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::{Duration, Instant};

use abib_migration::{
    Bilan, Compte, Disques, Genre, Navigateur, Raison, Refus, Volume, comptes, importer, navigateurs, peser,
};
use abib_widgets::page::Bouton;
use abib_widgets::{Dire, Geste, Page, Suite};

use crate::jeton::Jeton;
use crate::reglages::Message;

abib_textes::textes!("migration");

/// L'installateur choisit sa langue avant le système.
pub(crate) fn textes_en(langue: abib_textes::Langue) -> abib_textes::Textes {
    let (fr, en) =
        (include_str!("../../../textes/fr/migration.ftl"), include_str!("../../../textes/en/migration.ftl"));
    abib_textes::Textes::nouveau(langue, fr, en)
}

const GENRES: [(Genre, &str); 6] = [
    (Genre::Documents, "genre-documents"),
    (Genre::Images, "genre-images"),
    (Genre::Bureau, "genre-bureau"),
    (Genre::Musique, "genre-musique"),
    (Genre::Videos, "genre-videos"),
    (Genre::Telechargements, "genre-telechargements"),
];
/// Les quatre raisons, avec le titre de leur groupe.
const RAISONS: [(Raison, &str); 4] = [
    (Raison::EnLigne, "migration-raison-en-ligne"),
    (Raison::Illisible, "migration-raison-illisible"),
    (Raison::Lien, "migration-raison-lien"),
    (Raison::Technique, "migration-raison-technique"),
];
/// Son nom, puis la clé des gestes qui font sortir favoris et mots de passe.
const NAVIGATEURS: [(Navigateur, &str, &str); 6] = [
    (Navigateur::Chrome, "Chrome", "nav-chrome"),
    (Navigateur::Edge, "Edge", "nav-edge"),
    (Navigateur::Firefox, "Firefox", "nav-firefox"),
    (Navigateur::Brave, "Brave", "nav-brave"),
    (Navigateur::Opera, "Opera", "nav-opera"),
    (Navigateur::Safari, "Safari", "nav-safari"),
];
/// Assez pour reconnaître les fichiers, pas assez pour noyer la page.
const MONTRES: usize = 5;

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum Quoi {
    Commencer,
    Volume(usize),
    Cle,
    Ouvrir,
    Compte(usize),
    Genre(usize),
    Copier,
    Arreter,
    Fermer,
    Fichiers,
    Navigateurs,
    Importer,
    Revenir,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
enum Vue {
    #[default]
    Rien,
    Disques,
    Cle,
    Comptes,
    Choix,
    Copie,
    Fin,
    Navigateurs,
}

#[derive(Clone, Debug)]
pub(crate) enum Reponse {
    Disques(Option<Vec<Volume>>),
    /// Les comptes trouvés, et le volume à refermer.
    Ouvert(Vec<Compte>, String),
    /// Le poids de chaque genre du compte choisi : fichiers, octets.
    /// Fichiers, octets, et vrai si une partie ne se lit pas.
    Pesee(Vec<(u64, u64, bool)>),
    Avance(u64, u64),
    Fini(Bilan),
    Rate(String),
    /// Le travail qui répond, et sa réponse.
    De(Jeton, Box<Reponse>),
}

#[derive(Debug, Default)]
pub(crate) struct Reprise {
    vue: Vue,
    attend: bool,
    volumes: Option<Vec<Volume>>,
    volume: Option<Volume>,
    cle: String,
    monte: Option<String>,
    comptes: Vec<Compte>,
    compte: Option<Compte>,
    /// Genre, clé du texte, dossiers, coché.
    choix: Vec<(Genre, &'static str, Vec<PathBuf>, bool)>,
    poids: Vec<(u64, u64, bool)>,
    lus: (u64, u64),
    bilan: Bilan,
    mot: String,
    /// La page d'où l'on est venu lire les gestes des navigateurs.
    avant: Vue,
    trouves: Vec<Navigateur>,
    arret: Arc<AtomicBool>,
    /// Le dernier travail lancé. Les autres ne répondent plus.
    travail: Jeton,
}

fn dire(cle: &str) -> String {
    textes().dire(cle, &[])
}

/// Le dossier du compte pour ce genre, tel que la session le nomme.
pub(crate) fn arrivee(genre: Genre) -> PathBuf {
    let home = PathBuf::from(std::env::var_os("HOME").unwrap_or_default());
    let dirs =
        std::fs::read_to_string(abib_machine::configuration().join("user-dirs.dirs")).unwrap_or_default();
    dossier(&dirs, genre).map_or_else(|| home.join(genre.cle()), |d| home.join(d))
}

fn dossier(dirs: &str, genre: Genre) -> Option<String> {
    let debut = format!("{}=\"$HOME/", genre.cle());
    let ligne = dirs.lines().find_map(|l| l.strip_prefix(&debut))?;
    Some(ligne.trim_end_matches('"').to_owned()).filter(|d| !d.is_empty())
}

fn refus(e: &Refus) -> String {
    let t = textes();
    match e {
        Refus::SourceOuverteEnEcriture => dire("migration-refus-ecriture"),
        Refus::Place(manque) => t.dire("migration-refus-place", &[("taille", t.taille(*manque).into())]),
        Refus::CopieDifferente(chemin) => {
            let nom = chemin.file_name().unwrap_or_default().to_string_lossy().into_owned();
            t.dire("migration-refus-difference", &[("nom", nom.into())])
        }
        Refus::Annule => dire("arretee"),
        Refus::SourcePartie => dire("migration-refus-partie"),
        Refus::Ecriture(_) | Refus::DansLuiMeme => dire("migration-refus-disque"),
    }
}

/// `clair` vient de BitLocker, ou c'est le volume lui-même.
fn ouvrir(volume: &Volume, cle: &str) -> Result<Reponse, String> {
    let disques = Disques::ouvrir().map_err(|e| dire(crate::perdu("disques", "disques-absents")(e)))?;
    let clair = if volume.chiffre {
        disques
            .deverrouiller(volume, cle)
            .map_err(|e| dire(crate::perdu("disque chiffré", "cle-refusee")(e)))?
    } else {
        volume.objet.clone()
    };
    let point =
        disques.monter(&clair).map_err(|e| dire(crate::perdu("ancien disque", "disque-refuse")(e)))?;
    Ok(Reponse::Ouvert(comptes(&point), clair))
}

/// Ce que pèsent ces dossiers. Un dossier illisible n'est pas un dossier vide.
fn poids(dossiers: &[PathBuf], arret: &AtomicBool) -> (u64, u64, bool) {
    dossiers.iter().fold((0, 0, false), |(f, o, mal), d| match peser(d, |_| !arret.load(Ordering::Relaxed)) {
        Ok(p) => {
            let ici = p.laisses.iter().any(|(r, _)| *r == Raison::Illisible);
            (f + p.fichiers, o + p.octets, mal || ici)
        }
        Err(Refus::Annule) => (f, o, mal),
        Err(_) => (f, o, true),
    })
}

fn copier(
    choix: &[(Genre, Vec<PathBuf>)],
    arret: &AtomicBool,
    dire: &impl Fn(Reponse),
) -> Result<Bilan, String> {
    let mut total = Bilan::default();
    let (mut faits, mut lus, mut dernier) = (0_u64, 0_u64, Instant::now());
    for (genre, dossiers) in choix {
        for source in dossiers {
            let mut ici = 0;
            let bilan = importer(source, &arrivee(*genre), |bilan, octets| {
                ici = octets;
                if dernier.elapsed() > Duration::from_millis(200) {
                    dernier = Instant::now();
                    let fichiers = faits.saturating_add(bilan.copies).saturating_add(bilan.deja);
                    dire(Reponse::Avance(fichiers, lus.saturating_add(octets)));
                }
                !arret.load(Ordering::Relaxed)
            })
            .map_err(|e| refus(&e))?;
            lus = lus.saturating_add(ici);
            faits = faits.saturating_add(bilan.copies).saturating_add(bilan.deja);
            total.copies = total.copies.saturating_add(bilan.copies);
            total.deja = total.deja.saturating_add(bilan.deja);
            total.octets = total.octets.saturating_add(bilan.octets);
            total.renommes.extend(bilan.renommes);
            total.laisses.extend(bilan.laisses);
        }
    }
    Ok(total)
}

fn travailler(
    travail: Jeton,
    voix: &Dire<Message>,
    faire: impl FnOnce(&dyn Fn(Reponse)) -> Result<Reponse, String> + Send + 'static,
) {
    let voix = voix.clone();
    std::thread::spawn(move || {
        let dire = |r| voix.dire(Message::Reprise(Reponse::De(travail, Box::new(r))));
        dire(faire(&dire).unwrap_or_else(Reponse::Rate));
    });
}

fn demonter(objet: String) {
    std::thread::spawn(move || {
        if let Ok(d) = Disques::ouvrir() {
            crate::noter("disque à fermer", d.demonter(&objet));
        }
    });
}

impl Reprise {
    pub(crate) fn occupe(&self) -> bool {
        self.vue != Vue::Rien
    }

    pub(crate) fn lieu(&self) -> usize {
        20 + self.vue as usize
    }

    pub(crate) fn annonce(&self) -> &str {
        &self.mot
    }

    /// Lâche l'ancien disque : la personne peut le débrancher.
    fn refermer(&mut self) {
        self.arret.store(true, Ordering::Relaxed);
        if let Some(objet) = self.monte.take() {
            demonter(objet);
        }
    }

    fn total(&self) -> (u64, u64) {
        let coches = self.choix.iter().zip(&self.poids).filter(|((.., oui), _)| *oui);
        coches.fold((0, 0), |(f, o), (_, (a, b, _))| (f + a, o + b))
    }

    /// Un dossier qui ne se lit pas se tente quand même : le bilan dira ce qui manque (MIG-002).
    fn a_copier(&self) -> bool {
        self.choix.iter().zip(&self.poids).any(|((.., oui), (n, _, mal_lu))| *oui && (*n > 0 || *mal_lu))
    }

    pub(crate) fn page(&self, page: &mut Page<Quoi>) {
        let t = textes();
        let retour = || (dire("retour"), Bouton::Lien, Quoi::Fermer);
        let tete = |page: &mut Page<Quoi>, titre: &str, sous: &str| {
            page.tete(&dire(titre), sous);
            if !self.mot.is_empty() {
                page.erreur(&self.mot);
            }
        };
        let nom = |v: &Volume| if v.nom.is_empty() { dire("sans-nom") } else { v.nom.clone() };
        match self.vue {
            Vue::Rien => {
                page.section(&dire("reprise-titre"));
                page.note(&dire("reprise-dit"));
                page.boutons([(dire("reprise-commencer"), Bouton::Simple, Quoi::Commencer)]);
                page.rangee(&dire("nav-titre"), &dire("nav-sous"), "", false, Some(Quoi::Navigateurs));
            }
            Vue::Navigateurs => self.page_navigateurs(page),
            Vue::Disques => {
                tete(page, "disques-titre", &dire("lecture-seule"));
                match &self.volumes {
                    None => page.progres(None, &dire("disques-cherche")),
                    Some(v) if v.is_empty() => page.texte(&dire("disques-aucun")),
                    Some(volumes) => {
                        for (i, v) in volumes.iter().enumerate() {
                            let detail = if v.chiffre { dire("chiffre") } else { v.format.to_uppercase() };
                            page.rangee(&nom(v), &detail, &t.taille(v.taille), false, Some(Quoi::Volume(i)));
                        }
                    }
                }
                if self.attend {
                    page.progres(None, &dire("ouverture"));
                }
                page.espace(8.0);
                page.boutons([(dire("relire"), Bouton::Simple, Quoi::Commencer), retour()]);
            }
            Vue::Cle => {
                tete(page, "cle-titre", &self.volume.as_ref().map(nom).unwrap_or_default());
                page.texte(&dire("cle-dit"));
                page.champ(&dire("cle"), &self.cle, "000000-000000-…", false, Quoi::Cle);
                if self.attend {
                    page.progres(None, &dire("ouverture"));
                }
                page.boutons([(dire("ouvrir"), Bouton::Principal, Quoi::Ouvrir), retour()]);
            }
            Vue::Comptes => {
                tete(page, "comptes-titre", &dire("lecture-seule"));
                if self.comptes.is_empty() {
                    page.texte(&dire("comptes-aucun"));
                }
                for (i, c) in self.comptes.iter().enumerate() {
                    page.rangee(&c.nom, "", "", false, Some(Quoi::Compte(i)));
                }
                page.espace(8.0);
                page.boutons([retour()]);
            }
            Vue::Choix => {
                tete(page, "choix-titre", &self.compte.as_ref().map(|c| c.nom.clone()).unwrap_or_default());
                for (i, (_, cle, _, oui)) in self.choix.iter().enumerate() {
                    let detail = self.poids.get(i).map_or_else(
                        || dire("pesee"),
                        |(n, o, mal_lu)| {
                            let cle = if *mal_lu { "poids-mal-lu" } else { "poids" };
                            t.dire(cle, &[("n", (*n).into()), ("taille", t.taille(*o).into())])
                        },
                    );
                    page.option(&dire(cle), &detail, *oui, Quoi::Genre(i));
                }
                page.rangee(&dire("nav-titre"), &dire("nav-sous"), "", false, Some(Quoi::Navigateurs));
                let (_, octets) = self.total();
                let mot = if self.poids.is_empty() {
                    dire("copier")
                } else {
                    t.dire("copier-tant", &[("taille", t.taille(octets).into())])
                };
                page.boutons([(mot, Bouton::Principal, Quoi::Copier), retour()]);
                if !self.a_copier() {
                    // Le bouton est l'avant-dernière pièce : on le rend muet tant qu'il n'a rien à copier.
                    page.eteindre_quoi(
                        &Quoi::Copier,
                        &dire(if self.poids.is_empty() { "pesee" } else { "rien-choisi" }),
                    );
                }
            }
            Vue::Copie => {
                tete(page, "copie-titre", &dire("lecture-seule"));
                let (n, octets) = self.total();
                #[allow(clippy::cast_precision_loss, reason = "une barre d'avancement")]
                let part = (self.lus.1 as f32 / octets.max(1) as f32).min(0.99);
                page.espace(8.0);
                page.progres(Some(part), &dire("copie-titre"));
                let mots = [
                    ("n", self.lus.0.into()),
                    ("sur", n.into()),
                    ("taille", t.taille(self.lus.1).into()),
                    ("total", t.taille(octets).into()),
                ];
                page.texte(&t.dire("copie-avance", &mots));
                page.note(&dire("copie-dit"));
                page.boutons([(dire("arreter"), Bouton::Simple, Quoi::Arreter)]);
            }
            Vue::Fin => {
                let b = &self.bilan;
                let taille = t.taille(b.octets);
                let illisibles = b.laisses.iter().filter(|(r, _)| *r == Raison::Illisible).count();
                let titre = if illisibles == 0 { "fin-titre" } else { "fin-titre-incomplete" };
                page.tete(&dire(titre), &t.dire("fin-sous", &[("n", b.copies.into())]));
                if illisibles > 0 {
                    // Avant toute bonne nouvelle : sans elle, l'ancien disque pourrait être effacé trop tôt.
                    page.erreur(&t.dire("fin-illisibles", &[("n", illisibles.into())]));
                }
                page.texte(
                    &t.dire("migration-fin", &[("fichiers", b.copies.into()), ("taille", taille.into())]),
                );
                if b.deja > 0 {
                    page.note(&t.dire("fin-deja", &[("n", b.deja.into())]));
                }
                if !b.renommes.is_empty() {
                    page.note(&t.dire("fin-renommes", &[("n", b.renommes.len().into())]));
                }
                for (raison, cle) in RAISONS {
                    let ici: Vec<_> = b.laisses.iter().filter(|(r, _)| *r == raison).collect();
                    if ici.is_empty() {
                        continue;
                    }
                    page.section(&t.dire("groupe", &[("titre", dire(cle).into()), ("n", ici.len().into())]));
                    for (_, chemin) in ici.iter().take(MONTRES) {
                        page.note(&chemin.file_name().unwrap_or_default().to_string_lossy());
                    }
                }
                page.section(&dire("fin-suite"));
                page.rangee(&dire("nav-titre"), &dire("nav-sous"), "", false, Some(Quoi::Navigateurs));
                page.boutons([
                    (dire("voir"), Bouton::Principal, Quoi::Fichiers),
                    (dire("fini"), Bouton::Lien, Quoi::Fermer),
                ]);
            }
        }
    }

    /// MIG-003 : le navigateur fait sortir les siens, l'autre les reçoit. Aucun mot de passe ne passe par ABIB.
    fn page_navigateurs(&self, page: &mut Page<Quoi>) {
        let t = textes();
        page.tete(&dire("nav-titre"), &dire("nav-sous"));
        page.section(&dire("nav-ancien"));
        page.texte(&dire("nav-ancien-dit"));
        page.erreur(&dire("nav-clair"));
        let trouves =
            NAVIGATEURS.iter().filter(|(n, ..)| self.trouves.is_empty() || self.trouves.contains(n));
        for (_, nom, cle) in trouves {
            page.texte(&t.dire("nav-un", &[("nom", (*nom).into()), ("gestes", dire(cle).into())]));
        }
        page.note(&dire("nav-ferme"));
        page.section(&dire("nav-ici"));
        page.texte(&dire("nav-ici-dit"));
        if !self.mot.is_empty() {
            page.erreur(&self.mot);
        }
        page.boutons([
            (dire("nav-importer"), Bouton::Principal, Quoi::Importer),
            (dire("retour"), Bouton::Lien, Quoi::Revenir),
        ]);
    }

    pub(crate) fn geste(&mut self, quoi: Quoi, geste: Geste, voix: &Dire<Message>) -> Suite<Quoi> {
        match (quoi, geste) {
            (Quoi::Cle, Geste::Ecrire(texte)) => self.cle = texte,
            (Quoi::Cle, Geste::Valider) => self.ouvrir(voix),
            (_, Geste::Toucher) if self.attend => {}
            (quoi, Geste::Toucher) => return self.toucher(quoi, voix),
            _ => {}
        }
        Suite::Rien
    }

    fn ouvrir(&mut self, voix: &Dire<Message>) {
        let Some(volume) = self.volume.clone() else { return };
        self.mot.clear();
        self.attend = true;
        let cle = self.cle.clone();
        travailler(self.travail.changer(), voix, move |_| ouvrir(&volume, cle.trim()));
    }

    fn choisir(&mut self, compte: Compte, voix: &Dire<Message>) {
        self.choix = GENRES
            .iter()
            .filter_map(|(genre, cle)| {
                let dossiers: Vec<PathBuf> =
                    compte.dossiers.iter().filter(|(g, _)| g == genre).map(|(_, d)| d.clone()).collect();
                // Les téléchargements se retéléchargent : proposés, pas cochés.
                (!dossiers.is_empty()).then_some((*genre, *cle, dossiers, *genre != Genre::Telechargements))
            })
            .collect();
        self.compte = Some(compte);
        self.poids.clear();
        self.vue = Vue::Choix;
        self.arret = Arc::default();
        let (arret, dossiers) = (self.arret.clone(), self.choix.clone());
        travailler(self.travail.changer(), voix, move |_| {
            Ok(Reponse::Pesee(dossiers.iter().map(|(_, _, d, _)| poids(d, &arret)).collect()))
        });
    }

    fn toucher(&mut self, quoi: Quoi, voix: &Dire<Message>) -> Suite<Quoi> {
        self.mot.clear();
        match quoi {
            Quoi::Commencer => {
                self.vue = Vue::Disques;
                self.volumes = None;
                travailler(self.travail.changer(), voix, |_| {
                    Ok(Reponse::Disques(Disques::ouvrir().and_then(|d| d.volumes()).ok()))
                });
            }
            Quoi::Volume(i) => {
                let Some(volume) = self.volumes.as_ref().and_then(|v| v.get(i)).cloned() else {
                    return Suite::Rien;
                };
                let chiffre = volume.chiffre;
                self.volume = Some(volume);
                if chiffre {
                    self.vue = Vue::Cle;
                    return Suite::Tenir(Quoi::Cle);
                }
                self.ouvrir(voix);
            }
            Quoi::Ouvrir => self.ouvrir(voix),
            Quoi::Compte(i) => {
                if let Some(compte) = self.comptes.get(i).cloned() {
                    self.choisir(compte, voix);
                    return Suite::Tenir(Quoi::Genre(0));
                }
            }
            Quoi::Genre(i) => {
                if let Some((.., oui)) = self.choix.get_mut(i) {
                    *oui = !*oui;
                }
            }
            Quoi::Copier => {
                let choix: Vec<_> =
                    self.choix.iter().filter(|c| c.3).map(|(g, _, d, _)| (*g, d.clone())).collect();
                self.vue = Vue::Copie;
                self.lus = (0, 0);
                self.arret = Arc::default();
                let arret = self.arret.clone();
                travailler(self.travail.changer(), voix, move |dire| {
                    copier(&choix, &arret, &dire).map(Reponse::Fini)
                });
                return Suite::Tenir(Quoi::Arreter);
            }
            // Le fil finit son morceau, puis répond. Ce qui est déjà copié reste, et une reprise le saute.
            Quoi::Arreter => self.arret.store(true, Ordering::Relaxed),
            Quoi::Fichiers => {
                crate::machine::ouvrir_dossier(&arrivee(Genre::Documents));
            }
            Quoi::Fermer => {
                self.refermer();
                *self = Self::default();
                return Suite::Tenir(Quoi::Commencer);
            }
            Quoi::Navigateurs => {
                self.trouves = self.compte.as_ref().map(navigateurs).unwrap_or_default();
                self.avant = std::mem::replace(&mut self.vue, Vue::Navigateurs);
                return Suite::Tenir(Quoi::Importer);
            }
            Quoi::Revenir => {
                self.vue = std::mem::take(&mut self.avant);
                return Suite::Tenir(Quoi::Navigateurs);
            }
            Quoi::Importer => {
                if !crate::flatpak::presente("org.mozilla.firefox") {
                    self.mot = dire("nav-absent");
                    return Suite::Rien;
                }
                // La page d'import de Firefox. Déjà ouvert, il l'ajoute dans un onglet.
                let ordre = std::process::Command::new("/usr/bin/flatpak")
                    .args(["run", "org.mozilla.firefox", "about:preferences#general-migrate"])
                    .spawn();
                if ordre.is_err() {
                    self.mot = dire("nav-absent");
                }
            }
            Quoi::Cle => {}
        }
        Suite::Rien
    }

    pub(crate) fn recevoir(&mut self, reponse: Reponse, voix: &Dire<Message>) -> Suite<Quoi> {
        let reponse = match reponse {
            Reponse::De(travail, reponse) if travail != self.travail => {
                // Un disque ouvert pour une reprise quittée se referme, sauf si celle-ci s'en sert.
                if let Reponse::Ouvert(_, objet) = *reponse
                    && self.monte.as_ref() != Some(&objet)
                {
                    demonter(objet);
                }
                return Suite::Rien;
            }
            Reponse::De(_, reponse) => *reponse,
            autre => autre,
        };
        self.attend = false;
        match reponse {
            Reponse::De(..) => {}
            // La page a été quittée entre-temps : le disque ouvert se referme.
            Reponse::Ouvert(_, objet) if self.vue == Vue::Rien => {
                self.monte = Some(objet);
                self.refermer();
            }
            _ if self.vue == Vue::Rien => {}
            Reponse::Disques(volumes) => {
                if volumes.is_none() {
                    self.mot = dire("disques-absents");
                }
                self.volumes = Some(volumes.unwrap_or_default());
                let vide = self.volumes.as_ref().is_none_or(Vec::is_empty);
                return Suite::Tenir(if vide { Quoi::Commencer } else { Quoi::Volume(0) });
            }
            Reponse::Ouvert(comptes, objet) => {
                self.monte = Some(objet);
                self.cle.clear();
                self.comptes = comptes;
                self.vue = Vue::Comptes;
                if let [seul] = self.comptes.as_slice() {
                    let seul = seul.clone();
                    self.choisir(seul, voix);
                    return Suite::Tenir(Quoi::Genre(0));
                }
                return Suite::Tenir(if self.comptes.is_empty() { Quoi::Fermer } else { Quoi::Compte(0) });
            }
            Reponse::Pesee(poids) => {
                // Un dossier vide n'est pas un choix.
                let plein = |(n, _, mal_lu): &(u64, u64, bool)| *n > 0 || *mal_lu;
                let mut pleins = poids.iter().map(plein);
                self.choix.retain(|_| pleins.next().unwrap_or(true));
                self.poids = poids.into_iter().filter(plein).collect();
                return Suite::Tenir(if self.choix.is_empty() { Quoi::Fermer } else { Quoi::Genre(0) });
            }
            Reponse::Avance(fichiers, octets) => self.lus = (fichiers, octets),
            Reponse::Fini(bilan) => {
                self.bilan = bilan;
                self.refermer();
                self.vue = Vue::Fin;
                return Suite::Tenir(Quoi::Fichiers);
            }
            Reponse::Rate(mot) => {
                self.mot = mot;
                if self.vue == Vue::Copie {
                    self.vue = Vue::Choix;
                    return Suite::Tenir(Quoi::Copier);
                }
                if self.vue == Vue::Cle {
                    return Suite::Tenir(Quoi::Cle);
                }
            }
        }
        Suite::Rien
    }
}

impl Drop for Reprise {
    fn drop(&mut self) {
        self.refermer();
    }
}

#[cfg(test)]
mod essais {
    use super::*;

    #[test]
    fn le_dossier_d_arrivee_est_celui_de_la_session() {
        let dirs = "# x\nXDG_PICTURES_DIR=\"$HOME/Images\"\nXDG_DESKTOP_DIR=\"$HOME/\"\n";
        assert_eq!(dossier(dirs, Genre::Images).as_deref(), Some("Images"));
        assert_eq!(dossier(dirs, Genre::Bureau), None, "« $HOME/ » veut dire : pas de dossier");
        assert_eq!(dossier(dirs, Genre::Videos), None);
    }

    #[test]
    fn mig_002_la_fin_d_une_reprise_ne_coupe_pas_la_suivante() {
        let voix = Dire::nouvelle(|_| {});
        let ancienne = Reprise::default().travail;
        let mut r = Reprise::default();
        (r.vue, r.monte) = (Vue::Copie, Some("/b".into()));
        r.recevoir(Reponse::De(ancienne, Box::new(Reponse::Fini(Bilan::default()))), &voix);
        assert!(r.vue == Vue::Copie && r.monte.is_some() && !r.arret.load(Ordering::Relaxed));
        r.monte = None;
        let sienne = r.travail;
        r.recevoir(Reponse::De(sienne, Box::new(Reponse::Fini(Bilan::default()))), &voix);
        assert!(r.vue == Vue::Fin);
    }

    #[test]
    fn mig_002_un_dossier_illisible_reste_un_choix() {
        let ici = std::env::temp_dir().join(format!("abib-poids-{}", std::process::id()));
        std::fs::create_dir_all(ici.join("Images")).unwrap();
        std::fs::create_dir_all(ici.join("Vide")).unwrap();
        std::fs::write(ici.join("Images/a.jpg"), "a").unwrap();
        let genres = [(Genre::Documents, "Absent"), (Genre::Images, "Images"), (Genre::Videos, "Vide")];
        let mut r = Reprise::default();
        r.vue = Vue::Choix;
        r.choix = genres.iter().map(|(g, n)| (*g, "x", vec![ici.join(n)], true)).collect();
        let pesee = r.choix.iter().map(|c| poids(&c.2, &AtomicBool::default())).collect();
        r.recevoir(Reponse::Pesee(pesee), &Dire::nouvelle(|_| {}));
        assert_eq!(r.choix.iter().map(|c| c.0).collect::<Vec<_>>(), [Genre::Documents, Genre::Images]);
        r.choix[1].3 = false;
        assert!(r.a_copier(), "il se tente quand même");
        std::fs::remove_dir_all(ici).unwrap();
    }

    #[test]
    fn chaque_genre_et_chaque_raison_ont_leurs_mots() {
        for cle in GENRES.iter().map(|(_, c)| c).chain(RAISONS.iter().map(|(_, c)| c)) {
            assert_ne!(dire(cle), *cle);
        }
    }
}

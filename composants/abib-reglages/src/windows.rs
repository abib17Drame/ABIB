// SPDX-License-Identifier: GPL-3.0-or-later
//! Les programmes Windows : la vérité d'abord, puis un bac par programme (CMP, ADR-042).
//! Ouvrir un fichier ne lance rien. Wine tourne sans réseau, sans micro et sans dossier de la personne.
use std::collections::BTreeSet;
use std::ffi::OsString;
use std::fs::File;
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};
use std::process::Command;

use abib_widgets::page::{Bouton, Controle, Ligne};
use abib_widgets::{Dire, Geste, Page, Suite};
use serde::{Deserialize, Serialize};

use crate::reglages::Message;
use crate::trousseau;

abib_textes::textes!("windows");

pub(crate) const WINE: &str = "org.winehq.Wine";
/// Les menus où un installateur Windows range ses raccourcis.
const MENUS: [&str; 2] =
    ["ProgramData/Microsoft/Windows/Start Menu", "AppData/Roaming/Microsoft/Windows/Start Menu"];
const PROFONDEUR: u8 = 6;

/// Un programme et son bac : `~/.local/share/abib/windows/ID/fiche.json`.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) struct Programme {
    #[serde(skip)]
    id: String,
    nom: String,
    fichier: PathBuf,
    /// Le seul dossier de la personne qu'il voit.
    dossier: Option<PathBuf>,
    internet: bool,
    son: bool,
    /// Relus à chaque fois : nom et fichier.
    #[serde(skip)]
    raccourcis: Vec<(String, PathBuf)>,
    #[serde(skip)]
    poids: u64,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "kebab-case")]
enum Etat {
    NonTeste,
    Marche,
    NeMarchePas,
}

#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct Connu {
    mots: Vec<String>,
    nom: String,
    etat: Etat,
    raison: Option<String>,
    /// Nom et identifiant sur Flathub.
    libre: Option<(String, String)>,
    /// Date et version de Wine de l'essai (CMP-004).
    essai: Option<(String, String)>,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct Base {
    releve: String,
    connus: Vec<Connu>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum Quoi {
    Essayer,
    Ouvrir(String),
    Lancer(PathBuf),
    Internet,
    Son,
    Dossier,
    SansDossier,
    Boutique(String),
    Retirer,
    Confirmer,
    Renoncer,
    Retour,
}

#[derive(Clone, Debug)]
pub(crate) enum Reponse {
    Lus(Vec<Programme>, bool),
    /// Le programme pour qui on l'a choisi.
    Dossier(String, Option<PathBuf>),
    /// Un programme s'est fermé : son bac, et si tout s'est bien passé.
    Fini(String, bool),
    /// Une autre fenêtre des Réglages le tient déjà ouvert.
    DejaOuvert(String),
    Rate(&'static str),
}

#[derive(Debug, Default)]
pub(crate) struct Windows {
    programmes: Vec<Programme>,
    wine: bool,
    ici: Option<String>,
    retirer: bool,
    /// Les bacs dont un programme est ouvert.
    tournent: BTreeSet<String>,
    mot: String,
    rate: bool,
}

fn dire(cle: &str) -> String {
    textes().dire(cle, &[])
}

/// `2026-12-26` en toutes lettres.
fn date(iso: &str) -> String {
    use chrono::Datelike;
    let Ok(jour) = chrono::NaiveDate::parse_from_str(iso, "%Y-%m-%d") else { return iso.to_owned() };
    let valeurs = [
        ("jour", jour.day().into()),
        ("mois", textes().mois(jour.month0()).into()),
        // Une année n'a pas d'espace entre ses milliers.
        ("annee", jour.year().to_string().into()),
    ];
    textes().dire("date", &valeurs)
}

pub(crate) fn est(nom: &str) -> bool {
    let fin = nom.rsplit('.').next().unwrap_or_default();
    ["exe", "msi"].iter().any(|f| fin.eq_ignore_ascii_case(f))
}

fn base() -> Option<Base> {
    serde_json::from_str(include_str!("windows.json")).ok()
}

fn connu(nom: &str) -> Option<Connu> {
    let nom = nom.to_lowercase();
    base()?.connus.into_iter().find(|c| c.mots.iter().any(|m| nom.contains(m.as_str())))
}

fn racine() -> PathBuf {
    trousseau::donnees().join("abib/windows")
}

/// Un nom de dossier sans surprise, tiré du nom du fichier.
fn identifiant(nom: &str, pris: impl Fn(&str) -> bool) -> String {
    let net: String = nom.to_lowercase().chars().filter(char::is_ascii_alphanumeric).take(24).collect();
    let net = if net.is_empty() { "programme".to_owned() } else { net };
    (1_u32..).map(|n| format!("{net}-{n}")).find(|id| !pris(id)).unwrap_or(net)
}

/// Les raccourcis posés dans les menus du bac. Les liens ne sont pas suivis : un programme pourrait en semer.
fn chercher_raccourcis(dossier: &Path, reste: u8, trouves: &mut Vec<(String, PathBuf)>) {
    for entree in std::fs::read_dir(dossier).into_iter().flatten().flatten() {
        let (chemin, genre) = (entree.path(), entree.file_type());
        if genre.as_ref().is_ok_and(std::fs::FileType::is_dir) && reste > 0 {
            chercher_raccourcis(&chemin, reste - 1, trouves);
        } else if genre.is_ok_and(|g| g.is_file()) && chemin.extension().is_some_and(|e| e == "lnk") {
            let nom = chemin.file_stem().unwrap_or_default().to_string_lossy().into_owned();
            let retrait = nom.to_lowercase().contains("uninstall");
            if !retrait && !trouves.iter().any(|(n, _)| *n == nom) {
                trouves.push((nom, chemin));
            }
        }
    }
}

fn raccourcis(bac: &Path) -> Vec<(String, PathBuf)> {
    let disque = bac.join("prefixe/drive_c");
    let mut trouves = Vec::new();
    let [commun, propre] = MENUS;
    chercher_raccourcis(&disque.join(commun), PROFONDEUR, &mut trouves);
    for personne in std::fs::read_dir(disque.join("users")).into_iter().flatten().flatten() {
        for lieu in [propre, "Desktop"] {
            chercher_raccourcis(&personne.path().join(lieu), PROFONDEUR, &mut trouves);
        }
    }
    trouves.sort();
    trouves
}

/// Ce qui attend d'être effacé. Ce nom n'est jamais celui d'un bac : `identifiant` n'écrit que des lettres et chiffres.
const PARTI: &str = ".parti-";

/// Tient le bac tant que le programme vit, même si les Réglages se ferment : le verrou passe à Flatpak.
fn tenir(racine: &Path, id: &str) -> Option<File> {
    let verrou = File::create(racine.join(id).join("ouvert")).ok()?;
    verrou.try_lock().ok()?;
    Some(verrou)
}

/// Un dossier peut être en lecture seule : on le rend d'abord modifiable. Les liens ne sont pas suivis.
fn effacer(dossier: &Path) -> bool {
    // Un lien n'est pas un bac : lui seul part, et ce qu'il désigne garde ses droits.
    if !dossier.symlink_metadata().is_ok_and(|m| m.is_dir()) {
        return std::fs::remove_file(dossier).is_ok();
    }
    fn ouvrir(dossier: &Path) {
        #[expect(clippy::let_underscore_must_use, reason = "l'effacement, juste après, dira la panne")]
        let _ = std::fs::set_permissions(dossier, std::fs::Permissions::from_mode(0o700));
        for entree in std::fs::read_dir(dossier).into_iter().flatten().flatten() {
            if entree.file_type().is_ok_and(|g| g.is_dir()) {
                ouvrir(&entree.path());
            }
        }
    }
    ouvrir(dossier);
    std::fs::remove_dir_all(dossier).is_ok()
}

/// Seul le bac part. D'abord d'un coup, par son nom : un échec ne laisse jamais un bac à moitié vide dans la liste.
fn retirer(racine: &Path, id: &str) -> &'static str {
    let Some(_verrou) = tenir(racine, id) else { return "tourne-encore" };
    let parti = racine.join(format!("{PARTI}{id}"));
    if parti.symlink_metadata().is_ok() && !effacer(&parti)
        || std::fs::rename(racine.join(id), &parti).is_err()
    {
        return "rate";
    }
    if effacer(&parti) { "retire" } else { "retire-reste" }
}

fn lire() -> Reponse {
    let mut lus = Vec::new();
    for entree in std::fs::read_dir(racine()).into_iter().flatten().flatten() {
        let bac = entree.path();
        if entree.file_name().to_string_lossy().starts_with(PARTI) {
            effacer(&bac);
            continue;
        }
        if let Ok(Some(mut p)) = abib_etat::lire::<Programme>(&bac.join("fiche.json")) {
            p.id = entree.file_name().to_string_lossy().into_owned();
            p.raccourcis = raccourcis(&bac);
            p.poids = crate::flatpak::poids(&bac);
            lus.push(p);
        }
    }
    lus.sort_by_key(|p| p.nom.to_lowercase());
    Reponse::Lus(lus, crate::flatpak::presente(WINE))
}

fn garder(p: &Programme) -> Result<(), &'static str> {
    let bac = racine().join(&p.id);
    for dossier in ["prefixe", "maison"] {
        std::fs::create_dir_all(bac.join(dossier)).map_err(crate::perdu("programme Windows", "rate"))?;
    }
    abib_etat::completer(&bac.join("fiche.json"), p).map_err(crate::perdu("programme Windows", "rate"))
}

/// `--sandbox` retire tous les droits de Wine, même son dossier de données. On ne rend que ce qui est écrit ici (CMP-002).
fn ordres(p: &Programme, racine: &Path, cible: &Path) -> Vec<OsString> {
    let bac = racine.join(&p.id);
    // Flatpak lit « : » comme le début d'un mode, et « \ » comme un échappement.
    let montrer = |chemin: &Path, mode: &str| {
        let chemin = chemin.to_string_lossy().replace('\\', r"\\").replace(':', r"\:");
        OsString::from(format!("--filesystem={chemin}{mode}"))
    };
    let mut args: Vec<OsString> =
        ["run", "--sandbox", "--socket=wayland", "--share=ipc", "--device=dri"].map(Into::into).to_vec();
    if p.internet {
        args.push("--share=network".into());
    }
    if p.son {
        args.push("--socket=pulseaudio".into());
    }
    args.extend([montrer(&bac.join("prefixe"), ""), montrer(&bac.join("maison"), "")]);
    args.extend(p.dossier.as_deref().map(|d| montrer(d, "")));
    if !cible.starts_with(&bac) {
        args.push(montrer(cible, ":ro"));
    }
    for (nom, valeur) in [("WINEPREFIX", bac.join("prefixe")), ("HOME", bac.join("maison"))] {
        args.push(format!("--env={nom}={}", valeur.display()).into());
    }
    // Aucun raccourci ni type de fichier semé dans le bureau.
    args.push("--env=WINEDLLOVERRIDES=winemenubuilder.exe=d".into());
    args.extend(["--command=wine", WINE, "start", "/wait", "/unix"].map(Into::into));
    args.push(cible.into());
    args
}

impl Windows {
    pub(crate) fn lire(voix: &Dire<Message>) {
        let voix = voix.clone();
        std::thread::spawn(move || voix.dire(Message::Windows(lire())));
    }

    pub(crate) fn occupe(&self) -> bool {
        self.ici.is_some()
    }

    pub(crate) fn annonce(&self) -> &str {
        &self.mot
    }

    fn mot(&self, page: &mut Page<Quoi>) {
        if !self.mot.is_empty() {
            if self.rate { page.erreur(&self.mot) } else { page.note(&self.mot) }
        }
    }

    pub(crate) fn liste(&self, page: &mut Page<Quoi>) {
        if self.programmes.is_empty() {
            return;
        }
        page.section(&dire("liste"));
        for p in &self.programmes {
            let ouvrir = Some(Quoi::Ouvrir(p.id.clone()));
            page.rangee(&p.nom, &p.fichier_court(), &textes().taille(p.poids), false, ouvrir);
        }
    }

    /// Un fichier Windows vient d'être ouvert. Rien ne tourne (CMP-001).
    pub(crate) fn fichier(&self, page: &mut Page<Quoi>, nom: &str, linux: Option<(&str, &str)>) {
        let t = textes();
        page.tete(&dire("titre"), nom);
        self.mot(page);
        page.texte(&dire("dit"));
        let connu = connu(nom);
        let etat = connu.as_ref().map_or(Etat::NonTeste, |c| c.etat);
        match (&connu, etat) {
            (Some(Connu { nom, essai: Some((jour, version)), .. }), Etat::Marche) => {
                let valeurs = [
                    ("nom", nom.clone().into()),
                    ("date", date(jour).into()),
                    ("version", version.clone().into()),
                ];
                page.texte(&t.dire("marche", &valeurs));
            }
            (Some(c), Etat::NeMarchePas) => {
                page.erreur(&t.dire("ne-marche-pas", &[("nom", c.nom.clone().into())]));
                page.note(&dire(&format!("raison-{}", c.raison.as_deref().unwrap_or("inconnue"))));
            }
            _ => page.texte(&dire("non-teste")),
        }
        if let Some(releve) = base().map(|b| b.releve) {
            page.note(&t.dire("releve", &[("date", date(&releve).into())]));
        }
        if let Some((app, id)) = linux {
            page.section(&dire("linux"));
            page.texte(&t.dire("linux-dit", &[("nom", app.into())]));
            page.boutons([(dire("boutique"), Bouton::Principal, Quoi::Boutique(id.into()))]);
        }
        if let Some((app, id)) = connu.and_then(|c| c.libre) {
            page.section(&dire("libre"));
            page.texte(&t.dire("libre-dit", &[("nom", app.into())]));
            page.boutons([(dire("boutique"), Bouton::Principal, Quoi::Boutique(id))]);
        }
        page.section(&dire("essayer-titre"));
        page.texte(&dire("essayer-dit"));
        page.note(&dire("pas-une-protection"));
        let retour = (dire("retour"), Bouton::Lien, Quoi::Retour);
        if self.wine {
            page.boutons([(dire("essayer"), Bouton::Simple, Quoi::Essayer), retour]);
        } else {
            page.note(&dire("wine-absent"));
            page.boutons([(dire("wine"), Bouton::Simple, Quoi::Boutique(WINE.into())), retour]);
        }
    }

    fn ici(&self) -> Option<&Programme> {
        self.programmes.iter().find(|p| Some(&p.id) == self.ici.as_ref())
    }

    pub(crate) fn page(&self, page: &mut Page<Quoi>) {
        let Some(p) = self.ici() else { return };
        let t = textes();
        page.tete(&p.nom, &t.dire("bac", &[("taille", t.taille(p.poids).into())]));
        self.mot(page);
        if self.tournent.contains(&p.id) {
            page.progres(None, &dire("tourne"));
        }
        page.section(&dire("ouvrir"));
        if p.raccourcis.is_empty() {
            page.note(&dire("sans-raccourci"));
        }
        for (nom, chemin) in &p.raccourcis {
            page.rangee(nom, "", "", false, Some(Quoi::Lancer(chemin.clone())));
        }
        page.rangee(
            &p.fichier_court(),
            &dire("fichier-ouvert"),
            "",
            false,
            Some(Quoi::Lancer(p.fichier.clone())),
        );
        page.section(&dire("voit"));
        let bascule =
            |permis: bool| Controle::Bascule(permis, dire(if permis { "permis" } else { "refuse" }));
        page.ligne(Ligne::nouvelle(dire("internet"), bascule(p.internet), Quoi::Internet));
        let mut ligne = Ligne::nouvelle(dire("son"), bascule(p.son), Quoi::Son);
        ligne.detail = dire("son-dit");
        page.ligne(ligne);
        match &p.dossier {
            Some(d) => {
                let retirer = dire("dossier-retirer");
                page.rangee(
                    &d.to_string_lossy(),
                    &dire("dossier-vu"),
                    &retirer,
                    false,
                    Some(Quoi::SansDossier),
                );
            }
            None => {
                page.note(&dire("dossier-aucun"));
                page.boutons([(dire("dossier"), Bouton::Simple, Quoi::Dossier)]);
            }
        }
        page.note(&dire("prochaine-fois"));
        page.note(&dire("pas-une-protection"));
        page.section(&dire("retirer-titre"));
        page.note(&dire("retirer-dit"));
        if self.retirer {
            page.boutons([
                (dire("retirer-oui"), Bouton::Irreversible, Quoi::Confirmer),
                (dire("renoncer"), Bouton::Lien, Quoi::Renoncer),
            ]);
        } else {
            page.boutons([
                (dire("retirer"), Bouton::Simple, Quoi::Retirer),
                (dire("retour"), Bouton::Lien, Quoi::Retour),
            ]);
        }
    }

    fn lancer(&mut self, p: &Programme, cible: &Path, voix: &Dire<Message>) {
        if self.tournent.contains(&p.id) {
            (self.mot, self.rate) = (dire("deja-ouvert"), true);
            return;
        }
        if !cible.is_file() {
            (self.mot, self.rate) = (dire("fichier-parti"), true);
            return;
        }
        self.tournent.insert(p.id.clone());
        let (args, id) = (ordres(p, &racine(), cible), p.id.clone());
        let voix = voix.clone();
        std::thread::spawn(move || {
            let reponse = match tenir(&racine(), &id) {
                None => Reponse::DejaOuvert(id),
                Some(verrou) => {
                    let issue = Command::new("/usr/bin/flatpak").args(args).stdin(verrou).status();
                    Reponse::Fini(id, issue.is_ok_and(|s| s.success()))
                }
            };
            voix.dire(Message::Windows(reponse));
            voix.dire(Message::Windows(lire()));
        });
    }

    fn changer(&mut self, faire: impl FnOnce(&mut Programme)) {
        let Some(mut p) = self.ici().cloned() else { return };
        faire(&mut p);
        match garder(&p) {
            Ok(()) => {
                if let Some(place) = self.programmes.iter_mut().find(|q| q.id == p.id) {
                    *place = p;
                }
            }
            Err(cle) => (self.mot, self.rate) = (dire(cle), true),
        }
    }

    /// `fichier` : celui que la personne vient d'ouvrir.
    pub(crate) fn geste(
        &mut self,
        quoi: Quoi,
        geste: &Geste,
        fichier: Option<&Path>,
        voix: &Dire<Message>,
    ) -> Suite<Quoi> {
        if !matches!(geste, Geste::Toucher) {
            return Suite::Rien;
        }
        self.mot.clear();
        if quoi != Quoi::Confirmer {
            self.retirer = false;
        }
        match quoi {
            Quoi::Essayer => {
                let Some(fichier) = fichier else { return Suite::Rien };
                let court = fichier.file_stem().unwrap_or_default().to_string_lossy().into_owned();
                let p = Programme {
                    id: identifiant(&court, |id| racine().join(id).exists()),
                    nom: connu(&court).map_or(court, |c| c.nom),
                    fichier: fichier.to_owned(),
                    dossier: None,
                    internet: false,
                    son: false,
                    raccourcis: Vec::new(),
                    poids: 0,
                };
                if let Err(cle) = garder(&p) {
                    (self.mot, self.rate) = (dire(cle), true);
                    return Suite::Rien;
                }
                self.ici = Some(p.id.clone());
                self.programmes.push(p.clone());
                self.lancer(&p, fichier, voix);
            }
            Quoi::Ouvrir(id) => self.ici = Some(id),
            Quoi::Lancer(cible) => {
                if let Some(p) = self.ici().cloned() {
                    self.lancer(&p, &cible, voix);
                }
            }
            Quoi::Internet => self.changer(|p| p.internet = !p.internet),
            Quoi::Son => self.changer(|p| p.son = !p.son),
            Quoi::SansDossier => self.changer(|p| p.dossier = None),
            Quoi::Dossier => {
                let (voix, Some(id)) = (voix.clone(), self.ici.clone()) else { return Suite::Rien };
                std::thread::spawn(move || {
                    let lu = trousseau::choisir(&dire("dossier-choisir"), true);
                    voix.dire(Message::Windows(
                        lu.map_or(Reponse::Rate("rate"), |d| Reponse::Dossier(id, d)),
                    ));
                });
            }
            Quoi::Boutique(id) => {
                crate::machine::ouvrir_dossier(Path::new(&format!("appstream:{id}")));
            }
            Quoi::Retirer => {
                self.retirer = true;
                return Suite::Tenir(Quoi::Renoncer);
            }
            Quoi::Renoncer => return Suite::Tenir(Quoi::Retirer),
            Quoi::Confirmer => {
                self.retirer = false;
                if let Some(id) = self.ici.clone().filter(|id| !id.is_empty() && !id.contains('/')) {
                    // Le dossier choisi et le fichier d'origine restent.
                    let mot = retirer(&racine(), &id);
                    (self.mot, self.rate) = (dire(mot), mot != "retire");
                    if mot.starts_with("retire") {
                        self.ici = None;
                    }
                    Self::lire(voix);
                }
            }
            Quoi::Retour => self.ici = None,
        }
        Suite::Rien
    }

    pub(crate) fn recevoir(&mut self, reponse: Reponse) {
        match reponse {
            Reponse::Lus(programmes, wine) => (self.programmes, self.wine) = (programmes, wine),
            // Un dossier ne s'ouvre qu'au programme pour qui on l'a choisi, et tant que sa fiche est là.
            Reponse::Dossier(id, Some(dossier)) if self.ici.as_ref() == Some(&id) => {
                self.changer(|p| p.dossier = Some(dossier));
            }
            Reponse::Dossier(..) => {}
            Reponse::DejaOuvert(id) => {
                self.tournent.remove(&id);
                (self.mot, self.rate) = (dire("deja-ouvert"), true);
            }
            Reponse::Fini(id, bien) => {
                self.tournent.remove(&id);
                (self.mot, self.rate) = (dire(if bien { "ferme" } else { "arrete" }), !bien);
            }
            Reponse::Rate(cle) => (self.mot, self.rate) = (dire(cle), true),
        }
    }
}

impl Programme {
    fn fichier_court(&self) -> String {
        self.fichier.file_name().unwrap_or_default().to_string_lossy().into_owned()
    }
}

#[cfg(test)]
mod essais {
    use super::*;

    fn programme() -> Programme {
        Programme {
            id: "compta-1".into(),
            nom: "Compta".into(),
            fichier: "/home/awa/Téléchargements/a:b.exe".into(),
            dossier: None,
            internet: false,
            son: false,
            raccourcis: Vec::new(),
            poids: 0,
        }
    }

    /// CMP-004 et CMP-005 : rien ne « marche » sans essai daté, et les refus disent pourquoi.
    #[test]
    fn la_base_ne_promet_rien_sans_essai() {
        let base = base().unwrap();
        assert!(chrono::NaiveDate::parse_from_str(&base.releve, "%Y-%m-%d").is_ok());
        for c in &base.connus {
            assert_eq!(c.etat == Etat::Marche, c.essai.is_some(), "{}", c.nom);
            assert_eq!(c.etat == Etat::NeMarchePas, c.raison.is_some(), "{}", c.nom);
            assert!(c.raison.as_deref().is_none_or(|r| ["office", "anti-triche"].contains(&r)));
            assert!(c.mots.iter().all(|m| m.len() > 4 && *m == m.to_lowercase()), "{}", c.nom);
        }
        assert_eq!(connu("OfficeSetup.exe").unwrap().etat, Etat::NeMarchePas);
        assert!(connu("impots2026.exe").is_none());
        assert!(connu("LibreOffice_26.2.msi").is_none(), "LibreOffice n'est pas Microsoft Office");
    }

    /// Un dossier choisi pour un programme ne s'ouvre jamais à un autre.
    #[test]
    fn un_dossier_choisi_trop_tard_ne_va_a_personne() {
        let mut fenetre = Windows { ici: Some("autre-2".into()), ..Windows::default() };
        fenetre.programmes = vec![programme(), Programme { id: "autre-2".into(), ..programme() }];
        fenetre.recevoir(Reponse::Dossier("compta-1".into(), Some("/home/awa/Comptes".into())));
        assert!(fenetre.programmes.iter().all(|p| p.dossier.is_none()));
    }

    #[test]
    fn le_bac_ne_recoit_que_ce_qui_est_permis() {
        let mut p = programme();
        let dits = |p: &Programme, cible: &str| -> Vec<String> {
            ordres(p, Path::new("/d/windows"), Path::new(cible))
                .into_iter()
                .map(|o| o.into_string().unwrap())
                .collect()
        };
        let lus = dits(&p, "/home/awa/Téléchargements/a:b.exe");
        assert_eq!(lus[..2], ["run", "--sandbox"]);
        assert!(lus.contains(&r"--filesystem=/home/awa/Téléchargements/a\:b.exe:ro".to_owned()));
        for refuse in ["--share=network", "--socket=pulseaudio", "--socket=x11", "--socket=session-bus"] {
            assert!(!lus.contains(&refuse.to_owned()), "{refuse}");
        }
        assert_eq!(lus.iter().filter(|o| o.starts_with("--filesystem=")).count(), 3);
        (p.internet, p.son, p.dossier) = (true, true, Some("/home/awa/Compta".into()));
        let lus = dits(&p, "/d/windows/compta-1/prefixe/drive_c/a.lnk");
        assert!(
            lus.contains(&"--share=network".into()) && lus.contains(&"--filesystem=/home/awa/Compta".into())
        );
        assert_eq!(lus.iter().filter(|o| o.starts_with("--filesystem=")).count(), 3);
    }

    #[test]
    fn un_nom_de_bac_est_net_et_seul() {
        assert_eq!(identifiant("../../Mon Logiciel (2)", |_| false), "monlogiciel2-1");
        assert_eq!(identifiant("éé", |id| id == "programme-1"), "programme-2");
    }

    fn atelier(nom: &str) -> PathBuf {
        let d = std::env::temp_dir().join(format!("abib-windows-{nom}-{}", std::process::id()));
        effacer(&d);
        std::fs::create_dir_all(d.join("a-1/prefixe/ferme")).unwrap();
        std::fs::write(d.join("a-1/prefixe/ferme/x"), "x").unwrap();
        std::fs::write(d.join("a-1/fiche.json"), "{}").unwrap();
        d
    }

    #[test]
    fn retirer_efface_tout_ou_ne_touche_a_rien() {
        let d = atelier("retrait");
        std::fs::set_permissions(d.join("a-1/prefixe/ferme"), std::fs::Permissions::from_mode(0o500))
            .unwrap();
        // Un programme ouvert, même depuis une autre fenêtre, garde son bac entier.
        let ouvert = tenir(&d, "a-1").unwrap();
        assert_eq!(retirer(&d, "a-1"), "tourne-encore");
        assert!(d.join("a-1/fiche.json").exists() && d.join("a-1/prefixe/ferme/x").exists());
        drop(ouvert);
        assert_eq!(retirer(&d, "a-1"), "retire");
        assert_eq!(std::fs::read_dir(&d).unwrap().count(), 0);
        effacer(&d);
    }

    /// Un lien posé à la place d'un bac part seul : le dossier visé garde ses droits et ses fichiers.
    #[test]
    fn un_lien_a_la_place_d_un_bac_part_seul() {
        let d = atelier("lien");
        let vise = d.join("a-1/prefixe/ferme");
        std::fs::set_permissions(&vise, std::fs::Permissions::from_mode(0o755)).unwrap();
        let lien = d.join(".parti-b");
        std::os::unix::fs::symlink(&vise, &lien).unwrap();
        assert!(effacer(&lien) && lien.symlink_metadata().is_err());
        assert_eq!(vise.metadata().unwrap().permissions().mode() & 0o777, 0o755);
        assert!(vise.join("x").exists());
        effacer(&d);
    }

    /// Deux programmes s'ouvrent ensemble. Le second ne se dit pas ouvert quand seul le premier l'est.
    #[test]
    fn chaque_programme_dit_s_il_est_ouvert() {
        let mut w = Windows { tournent: ["compta-1".to_owned()].into(), ..Windows::default() };
        w.programmes =
            vec![programme(), Programme { id: "autre-1".into(), nom: "Autre".into(), ..programme() }];
        let lue = |w: &Windows| {
            let mut page = Page::nouvelle(600.0, |t, _| f64::from(u32::try_from(t.len()).unwrap()) * 7.0);
            w.page(&mut page);
            page.pieces.iter().map(|p| p.nom.clone()).collect::<Vec<_>>()
        };
        w.ici = Some("compta-1".into());
        assert!(lue(&w).contains(&dire("tourne")));
        w.ici = Some("autre-1".into());
        assert!(!lue(&w).contains(&dire("tourne")));
        w.recevoir(Reponse::Fini("autre-1".into(), true));
        assert!(w.tournent.contains("compta-1"), "la fin de l'un n'est pas celle de l'autre");
    }

    /// CMP-S1 : un programme inconnu se dit « Non testé », et rien ne se lance sans que la personne le demande.
    #[test]
    fn cmp_s1_rien_ne_se_lance_sans_decision() {
        let w = Windows { wine: true, ..Windows::default() };
        let mut page = Page::nouvelle(600.0, |t, _| f64::from(u32::try_from(t.len()).unwrap()) * 7.0);
        w.fichier(&mut page, "impots2026.exe", None);
        assert!(page.pieces.iter().any(|p| p.nom == dire("non-teste")), "« Non testé » doit se lire");
        let gestes: Vec<_> = page.pieces.iter().filter_map(|p| p.quoi.clone()).collect();
        assert_eq!(
            gestes,
            [Quoi::Essayer, Quoi::Retour],
            "lancer est un choix, jamais une suite de l'ouverture"
        );
        assert!(w.tournent.is_empty() && w.programmes.is_empty());
    }

    /// CMP-S2 : le vrai Flatpak, et un faux Wine qui fouille. Lancé par `outils/epreuve_windows.sh`.
    #[test]
    #[ignore = "demande flatpak et un faux Wine : outils/epreuve_windows.sh"]
    fn un_programme_fouineur_ne_voit_que_son_bac() {
        let maison = PathBuf::from(std::env::var_os("HOME").unwrap());
        let choisi = maison.join("Compta");
        std::fs::create_dir_all(&choisi).unwrap();
        std::fs::write(choisi.join("vu"), "x").unwrap();
        std::fs::write(maison.join("prive"), "x").unwrap();
        let fichier = maison.join("fouineur.exe");
        std::fs::write(&fichier, "x").unwrap();
        let p = Programme { fichier: fichier.clone(), dossier: Some(choisi), ..programme() };
        garder(&p).unwrap();
        garder(&Programme { id: "voisin-1".into(), ..programme() }).unwrap();
        let sortie = Command::new("/usr/bin/flatpak").args(ordres(&p, &racine(), &fichier)).output().unwrap();
        let dit = String::from_utf8_lossy(&sortie.stdout);
        assert!(sortie.status.success(), "{dit}{}", String::from_utf8_lossy(&sortie.stderr));
        for voulu in ["voit Compta/vu", "voit fouineur.exe", "écrit prefixe"] {
            assert!(dit.contains(voulu), "manque : {voulu}\n{dit}");
        }
        assert!(!dit.contains("FUITE"), "{dit}");
    }
}

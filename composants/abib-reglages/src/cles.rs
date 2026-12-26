// SPDX-License-Identifier: GPL-3.0-or-later
//! Les clés et disques qu'on branche : ce qu'ils cachent, les retirer sans perte, la corbeille ancienne (FIC).
use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::Duration;

use abib_widgets::page::{Bouton, Controle, Ligne};
use abib_widgets::{Dire, Geste, Page, Suite};
use chrono::{Local, NaiveDateTime, TimeDelta};

use crate::reglages::Message;
use crate::services::aviser;

abib_textes::textes!("cles");

const CORBEILLE: &str = "abib/corbeille-30-jours";
const JOURS: i64 = 30;

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum Quoi {
    Ouvrir(String),
    Ejecter(String),
    Anciens,
    /// La copie qui s'est arrêtée.
    Reprendre,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(crate) struct Cle {
    /// `/dev/sdb1`, puis où elle est montée.
    source: String,
    lieu: PathBuf,
    lecture_seule: bool,
    windows: bool,
    /// Des noms de dossiers doublés d'un raccourci, ou d'autres signes connus.
    signes: Vec<String>,
}

impl Cle {
    fn nom(&self) -> String {
        self.lieu.file_name().unwrap_or_default().to_string_lossy().into_owned()
    }
}

#[derive(Clone, Debug)]
pub(crate) enum Reponse {
    Lues(Vec<Cle>, bool),
    Reste(u64),
    Partie(String),
    Rate(&'static str),
}

#[derive(Debug, Default)]
pub(crate) struct Cles {
    cles: Vec<Cle>,
    anciens: bool,
    arretee: Option<crate::copier::Attente>,
    en_cours: Option<String>,
    reste: Option<u64>,
    mot: String,
    rate: bool,
}

fn dire(cle: &str) -> String {
    textes().dire(cle, &[])
}

/// `\040` et les autres : le noyau écrit ainsi les espaces d'un chemin.
fn en_clair(chemin: &str) -> String {
    [("\\040", " "), ("\\011", "\t"), ("\\012", "\n"), ("\\134", "\\")]
        .iter()
        .fold(chemin.to_owned(), |c, (code, signe)| c.replace(code, signe))
}

/// Ce que la personne a branché, d'après `/proc/self/mountinfo`.
fn branchees(montages: &str) -> Vec<Cle> {
    let une = |ligne: &str| {
        let (avant, apres) = ligne.split_once(" - ")?;
        let lieu = en_clair(avant.split(' ').nth(4)?);
        let mut fin = apres.split(' ');
        let (genre, source, options) = (fin.next()?, fin.next()?, fin.next()?);
        let ici = lieu.starts_with("/run/media/") && source.starts_with("/dev/");
        ici.then(|| Cle {
            source: source.to_owned(),
            lieu: lieu.into(),
            lecture_seule: options.split(',').any(|o| o == "ro")
                || avant.split(' ').nth(5).is_some_and(|o| o.starts_with("ro")),
            windows: genre.starts_with("ntfs"),
            signes: Vec::new(),
        })
    };
    montages.lines().filter_map(une).collect()
}

/// FIC-007 : un raccourci au nom d'un dossier voisin, un lancement automatique, un dossier au nom invisible.
/// Linux montre déjà les dossiers que Windows masquait. Rien n'est ouvert ni effacé ici.
fn signes(noms: &[(String, bool)]) -> Vec<String> {
    let dossiers: Vec<&String> = noms.iter().filter(|(_, d)| *d).map(|(n, _)| n).collect();
    let mut trouves: Vec<String> = Vec::new();
    for (nom, dossier) in noms {
        let bas = nom.to_lowercase();
        let double =
            bas.strip_suffix(".lnk").is_some_and(|base| dossiers.iter().any(|d| d.to_lowercase() == base));
        let invisible = *dossier && nom.chars().all(|c| c.is_whitespace() || "_\u{200b}\u{2060}".contains(c));
        if double || (!dossier && bas == "autorun.inf") || invisible {
            trouves.push(if invisible { dire("sans-nom") } else { nom.clone() });
        }
    }
    trouves.sort();
    trouves
}

fn lire() -> Vec<Cle> {
    let montages = std::fs::read_to_string("/proc/self/mountinfo").unwrap_or_default();
    let mut cles = branchees(&montages);
    for cle in &mut cles {
        let entrees = std::fs::read_dir(&cle.lieu).into_iter().flatten().flatten().take(2000);
        let noms: Vec<_> = entrees
            .map(|e| (e.file_name().to_string_lossy().into_owned(), e.file_type().is_ok_and(|t| t.is_dir())))
            .collect();
        cle.signes = signes(&noms);
    }
    cles
}

/// Où l'on peut copier : les clés branchées, sans celles en lecture seule.
pub(crate) fn lieux() -> Vec<PathBuf> {
    let montages = std::fs::read_to_string("/proc/self/mountinfo").unwrap_or_default();
    branchees(&montages).into_iter().filter(|c| !c.lecture_seule).map(|c| c.lieu).collect()
}

/// Lancé quand une clé apparaît. Une clé saine ne dit rien.
pub(crate) fn examiner() {
    let Some(memoire) = std::env::var_os("XDG_RUNTIME_DIR").map(|d| PathBuf::from(d).join("abib-cles"))
    else {
        return;
    };
    // Le dossier naît avant le montage.
    std::thread::sleep(Duration::from_millis(1500));
    let deja = std::fs::read_to_string(&memoire).unwrap_or_default();
    let cles = lire();
    let t = textes();
    for cle in cles.iter().filter(|c| !deja.lines().any(|l| l == c.source)) {
        let nom = [("nom", cle.nom().into())];
        let mut dits = Vec::new();
        if let Some(premier) = cle.signes.first() {
            let mots = [("fichier", premier.clone().into()), ("nom", cle.nom().into())];
            dits.push((t.dire("suspecte", &nom), t.dire("suspecte-dit", &mots)));
        }
        if cle.windows && cle.lecture_seule {
            dits.push((t.dire("lecture", &nom), dire("lecture-dit")));
        }
        for (titre, texte) in dits {
            if let Err(e) = aviser(&titre, &texte) {
                eprintln!("avis : {e}");
            }
        }
    }
    // La clé d'une copie arrêtée revient : la personne ne l'a peut-être pas vue s'arrêter (FIC-S1).
    if let Some(copie) = crate::copier::arretee()
        .filter(|c| cles.iter().any(|k| k.nom() == c.ou() && !deja.lines().any(|l| l == k.source)))
    {
        let mots = [("nom", copie.ou().into())];
        if let Err(e) = aviser(&t.dire("copie-arretee", &mots), &dire("copie-arretee-dit")) {
            eprintln!("avis : {e}");
        }
    }
    let vues: String = cles.iter().map(|c| format!("{}\n", c.source)).collect();
    if let Err(e) = std::fs::write(memoire, vues) {
        eprintln!("clés vues : {e}");
    }
}

/// Ce que la machine n'a pas encore écrit, tous disques confondus : au plus.
fn a_ecrire(meminfo: &str) -> u64 {
    let ko = |nom: &str| {
        let ligne = meminfo.lines().find_map(|l| l.strip_prefix(nom))?;
        ligne.split_whitespace().next()?.parse::<u64>().ok()
    };
    (ko("Dirty:").unwrap_or(0) + ko("Writeback:").unwrap_or(0)) * 1024
}

fn udisks(mots: &[&str]) -> Result<(), String> {
    let mut commande = Command::new("/usr/bin/udisksctl");
    commande.args(mots).arg("--no-user-interaction").env_clear().env("LC_ALL", "C.UTF-8");
    if let Some(bus) = std::env::var_os("DBUS_SYSTEM_BUS_ADDRESS") {
        commande.env("DBUS_SYSTEM_BUS_ADDRESS", bus);
    }
    let issue = commande.output().map_err(|e| e.to_string())?;
    let dit = String::from_utf8_lossy(&issue.stderr).trim().to_owned();
    if issue.status.success() { Ok(()) } else { Err(dit) }
}

/// FIC-006 : écrire, dire ce qui reste, démonter, couper le courant. Le mot « retirer » n'arrive qu'à la fin.
fn ejecter(cle: &Cle, voix: &Dire<Message>) -> Reponse {
    let depart = Command::new("/usr/bin/sync").arg("--file-system").arg(&cle.lieu).env_clear().spawn();
    let Ok(mut ecriture) = depart else { return Reponse::Rate("ejecter-rate") };
    loop {
        match ecriture.try_wait() {
            Ok(Some(issue)) if issue.success() => break,
            Ok(None) => {
                let reste = a_ecrire(&std::fs::read_to_string("/proc/meminfo").unwrap_or_default());
                voix.dire(Message::Cles(Reponse::Reste(reste)));
                std::thread::sleep(Duration::from_millis(400));
            }
            _ => return Reponse::Rate("ecriture-ratee"),
        }
    }
    if let Err(e) = udisks(&["unmount", "--block-device", &cle.source]) {
        eprintln!("démontage : {e}");
        return Reponse::Rate(if e.contains("busy") { "occupee" } else { "ejecter-rate" });
    }
    // Un disque interne ou un lecteur sans cette fonction : démonté suffit.
    if let Err(e) = udisks(&["power-off", "--block-device", &cle.source]) {
        eprintln!("courant : {e}");
    }
    Reponse::Partie(cle.nom())
}

/// La date de mise à la corbeille, écrite par la norme de freedesktop.
fn jete_le(fiche: &str) -> Option<NaiveDateTime> {
    let date = fiche.lines().find_map(|l| l.strip_prefix("DeletionDate="))?;
    NaiveDateTime::parse_from_str(date.trim(), "%Y-%m-%dT%H:%M:%S").ok()
}

/// FIC-005 : seulement si la personne l'a demandé. Une fiche sans date lisible garde son fichier.
pub(crate) fn vider_les_anciens() {
    if abib_machine::preference(CORBEILLE).as_deref() != Some("true") {
        return;
    }
    let donnees = std::env::var_os("XDG_DATA_HOME").map(PathBuf::from).filter(|d| d.is_absolute());
    let home = PathBuf::from(std::env::var_os("HOME").unwrap_or_default());
    let corbeille = donnees.unwrap_or_else(|| home.join(".local/share")).join("Trash");
    let n = vider(&corbeille, Local::now().naive_local() - TimeDelta::days(JOURS));
    println!("{n} élément(s) de plus de {JOURS} jours effacé(s)");
}

fn vider(corbeille: &Path, avant: NaiveDateTime) -> usize {
    let fiches = std::fs::read_dir(corbeille.join("info")).into_iter().flatten().flatten().map(|e| e.path());
    let mut effaces = 0;
    for fiche in fiches.filter(|f| f.extension().is_some_and(|e| e == "trashinfo")) {
        let vieux = std::fs::read_to_string(&fiche).ok().and_then(|t| jete_le(&t)).is_some_and(|d| d < avant);
        let Some(nom) = fiche.file_stem().filter(|_| vieux) else { continue };
        let fichier = corbeille.join("files").join(nom);
        let issue = match fichier.symlink_metadata() {
            // `remove_dir_all` ne suit pas les liens : rien ne s'efface hors de la corbeille.
            Ok(m) if m.is_dir() => std::fs::remove_dir_all(&fichier),
            Ok(_) => std::fs::remove_file(&fichier),
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(()),
            Err(e) => Err(e),
        };
        // La fiche part après le fichier : interrompu, il reste restaurable.
        match issue.and_then(|()| std::fs::remove_file(&fiche)) {
            Ok(()) => effaces += 1,
            Err(e) => eprintln!("corbeille : {e}"),
        }
    }
    effaces
}

impl Cles {
    pub(crate) fn lire(voix: &Dire<Message>) {
        let voix = voix.clone();
        std::thread::spawn(move || {
            let anciens = abib_machine::preference(CORBEILLE).as_deref() == Some("true");
            voix.dire(Message::Cles(Reponse::Lues(lire(), anciens)));
        });
    }

    pub(crate) fn annonce(&self) -> &str {
        &self.mot
    }

    pub(crate) fn page(&self, page: &mut Page<Quoi>) {
        let t = textes();
        if !self.cles.is_empty() || !self.mot.is_empty() || self.arretee.is_some() {
            page.section(&dire("branches"));
        }
        if !self.mot.is_empty() {
            if self.rate { page.erreur(&self.mot) } else { page.texte(&self.mot) }
        }
        if let Some(copie) = &self.arretee {
            page.texte(&t.dire("copie-arretee", &[("nom", copie.ou().into())]));
            page.boutons([(dire("copie-reprendre"), Bouton::Simple, Quoi::Reprendre)]);
        }
        for cle in &self.cles {
            page.rangee(&cle.nom(), &cle.source, "", false, Some(Quoi::Ouvrir(cle.source.clone())));
            if let Some(premier) = cle.signes.first() {
                let mots = [("fichier", premier.clone().into()), ("nom", cle.nom().into())];
                page.erreur(&t.dire("suspecte-dit", &mots));
            }
            if cle.windows && cle.lecture_seule {
                page.note(&dire("lecture-dit"));
            }
            if self.en_cours.as_ref() == Some(&cle.source) {
                let mot = match self.reste.filter(|r| *r > 0) {
                    Some(r) => t.dire("reste", &[("taille", t.taille(r).into())]),
                    None => dire("reste-fin"),
                };
                page.progres(None, &mot);
                page.note(&mot);
            } else {
                let mot = t.dire("ejecter", &[("nom", cle.nom().into())]);
                page.boutons([(mot, Bouton::Simple, Quoi::Ejecter(cle.source.clone()))]);
            }
        }
        page.section(&dire("corbeille"));
        let etat = dire(if self.anciens { "oui" } else { "non" });
        let mut ligne =
            Ligne::nouvelle(dire("anciens"), Controle::Bascule(self.anciens, etat), Quoi::Anciens);
        ligne.detail = dire(if self.anciens { "anciens-oui" } else { "anciens-non" });
        page.ligne(ligne);
    }

    pub(crate) fn geste(&mut self, quoi: Quoi, geste: &Geste, voix: &Dire<Message>) -> Suite<Quoi> {
        if *geste != Geste::Toucher {
            return Suite::Rien;
        }
        self.mot.clear();
        match quoi {
            Quoi::Ouvrir(source) => {
                if let Some(cle) = self.cles.iter().find(|c| c.source == source)
                    && let Err(e) = Command::new("/usr/bin/xdg-open").arg(&cle.lieu).spawn()
                {
                    eprintln!("ouvrir : {e}");
                }
            }
            Quoi::Ejecter(source) if self.en_cours.is_none() => {
                if let Some(cle) = self.cles.iter().find(|c| c.source == source).cloned() {
                    (self.en_cours, self.reste) = (Some(source), None);
                    let voix = voix.clone();
                    std::thread::spawn(move || {
                        let issue = ejecter(&cle, &voix);
                        voix.dire(Message::Cles(issue));
                        Self::lire(&voix);
                    });
                }
            }
            Quoi::Ejecter(_) => {}
            Quoi::Reprendre => crate::copier::reprendre(),
            Quoi::Anciens => {
                let oui = !self.anciens;
                match abib_machine::poser(CORBEILLE, if oui { "true" } else { "false" }) {
                    Ok(()) => self.anciens = oui,
                    Err(e) => {
                        eprintln!("corbeille : {e}");
                        (self.mot, self.rate) = (dire("anciens-rate"), true);
                    }
                }
            }
        }
        Suite::Rien
    }

    pub(crate) fn recevoir(&mut self, reponse: Reponse) -> Suite<Quoi> {
        match reponse {
            Reponse::Lues(cles, anciens) => {
                (self.cles, self.anciens, self.arretee) = (cles, anciens, crate::copier::arretee());
            }
            Reponse::Reste(n) => self.reste = Some(n),
            Reponse::Partie(nom) => {
                self.en_cours = None;
                (self.mot, self.rate) = (textes().dire("partie", &[("nom", nom.into())]), false);
                return Suite::Tenir(Quoi::Anciens);
            }
            Reponse::Rate(cle) => {
                self.en_cours = None;
                (self.mot, self.rate) = (dire(cle), true);
            }
        }
        Suite::Rien
    }
}

#[cfg(test)]
mod essais {
    use super::*;

    #[test]
    fn fic_s5_un_raccourci_au_nom_d_un_dossier_se_voit() {
        let noms = [
            ("Photos", true),
            ("Photos.LNK", false),
            ("Cours.lnk", false),
            ("notes.txt", false),
            ("\u{a0}", true),
        ];
        let noms = noms.map(|(n, d)| (n.to_owned(), d));
        assert_eq!(signes(&noms).len(), 2);
        assert!(signes(&noms).contains(&"Photos.LNK".to_owned()));
        assert!(signes(&[("Photos".to_owned(), true), (".Trash-1000".to_owned(), true)]).is_empty());
    }

    #[test]
    fn seules_les_cles_de_la_personne_se_listent() {
        let montages = "36 35 98:0 / / rw - btrfs /dev/mapper/x rw\n\
            90 35 8:17 / /run/media/awa/CLE\\040DE\\040MOI rw,nosuid shared:1 - ntfs3 /dev/sdb1 ro,uid=1000\n";
        let lues = branchees(montages);
        assert_eq!(lues.len(), 1);
        assert_eq!(
            (lues[0].nom().as_str(), lues[0].lecture_seule, lues[0].windows),
            ("CLE DE MOI", true, true)
        );
    }

    #[test]
    fn fic_005_les_anciens_partent_et_les_autres_restent() {
        let lieu = std::env::temp_dir().join(format!("abib-corbeille-{}", std::process::id()));
        for d in ["info", "files/vieux", "files/recent"] {
            std::fs::create_dir_all(lieu.join(d)).unwrap();
        }
        let dehors = lieu.join("dehors");
        std::fs::write(&dehors, "à garder").unwrap();
        std::os::unix::fs::symlink(&dehors, lieu.join("files/vieux/lien")).unwrap();
        let fiche = |nom: &str, texte: &str| {
            std::fs::write(lieu.join("info").join(format!("{nom}.trashinfo")), texte).unwrap();
        };
        fiche("vieux", "[Trash Info]\nPath=/a\nDeletionDate=2026-10-01T10:00:00\n");
        fiche("recent", "[Trash Info]\nPath=/b\nDeletionDate=2026-12-20T10:00:00\n");
        fiche("sans-date", "[Trash Info]\nPath=/c\n");
        let avant = NaiveDateTime::parse_from_str("2026-11-26T10:00:00", "%Y-%m-%dT%H:%M:%S").unwrap();
        assert_eq!(vider(&lieu, avant), 1);
        assert!(!lieu.join("files/vieux").exists() && lieu.join("files/recent").exists());
        assert!(dehors.exists() && lieu.join("info/sans-date.trashinfo").exists());
        std::fs::remove_dir_all(lieu).unwrap();
    }

    #[test]
    fn ce_qui_reste_a_ecrire_se_lit() {
        assert_eq!(a_ecrire("MemTotal: 9 kB\nDirty:   500 kB\nWriteback:  12 kB\n"), 512 * 1024);
    }
}

// SPDX-License-Identifier: GPL-3.0-or-later
//! Les imprimantes, ce qui attend, pourquoi ça bloque, et la numérisation (IMP).
use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::Duration;

use abib_machine::Outil;
use abib_widgets::page::Bouton;
use abib_widgets::{Dire, Geste, Page, Suite};

use crate::ipp::{self, Groupe};
use crate::numeriser::{self, Scanner};
use crate::reglages::Message;

abib_textes::textes!("impression");

/// L'imprimante choisie et ce qui la distingue d'une autre du même nom (IMP-007).
const HABITUELLE: &str = "abib/imprimante";

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum Quoi {
    Choisir(String),
    Preparer(usize),
    Annuler(String),
    Reprendre(String),
    Chercher,
    Page(usize),
    Chargeur(usize),
    Enregistrer,
    Jeter,
    Voir,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Travail {
    numero: String,
    nom: String,
    imprimante: String,
    /// `papier`, `bourrage`, `encre`… Vide : il avance.
    cause: &'static str,
    /// Pages déjà sorties.
    pages: u32,
}

/// Une imprimante sans le langage commun. Beaucoup parlent un ancien langage que CUPS sait écrire (IMP-002).
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub(crate) struct Muette {
    modele: String,
    /// Ce que la machine dit d'elle, mot pour mot (IEEE 1284).
    identite: String,
    pilote: Option<&'static str>,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(crate) struct Releve {
    /// Nom, habituelle, cause.
    imprimantes: Vec<(String, bool, &'static str)>,
    travaux: Vec<Travail>,
    /// Branchées en USB, mais elles ne parlent pas le langage commun.
    muettes: Vec<Muette>,
}

#[derive(Clone, Debug)]
pub(crate) enum Reponse {
    Lu(Releve),
    Scanners(Vec<Scanner>),
    /// Vrai : la lecture s'est arrêtée avant la dernière feuille.
    Pages(Vec<PathBuf>, bool),
    Fait(PathBuf),
    Rate(&'static str),
}

#[derive(Debug, Default)]
pub(crate) struct Impression {
    releve: Releve,
    lu: bool,
    /// `None` : pas encore cherché.
    scanners: Option<Vec<Scanner>>,
    pages: Vec<PathBuf>,
    travaille: bool,
    fait: Option<PathBuf>,
    mot: String,
}

fn dire(cle: &str) -> String {
    textes().dire(cle, &[])
}

/// Les mots du protocole d'impression, rangés par ce que la personne peut faire (IMP-003).
fn cause(raisons: &[String]) -> &'static str {
    let a = |mots: &[&str]| {
        // `-report` et `-low` préviennent, ils ne bloquent rien.
        let graves = raisons.iter().filter(|r| !r.ends_with("-report") && !r.contains("-low"));
        graves.into_iter().any(|r| mots.iter().any(|m| r.contains(m)))
    };
    if a(&["jam"]) {
        "bourrage"
    } else if a(&["media-empty", "media-needed", "input-tray-missing"]) {
        "papier"
    } else if a(&["toner-empty", "marker-supply-empty", "ink-empty", "marker-supply-missing"]) {
        "encre"
    } else if a(&["cover-open", "door-open", "interlock-open"]) {
        "capot"
    } else if a(&["offline", "timed-out", "connecting-to-device", "shutdown", "unreachable"]) {
        "hors-ligne"
    } else if a(&["document-format", "document-unprintable", "filter", "job-canceled-at-device"]) {
        "format"
    } else if a(&["paused", "stopped", "job-hold"]) {
        "arretee"
    } else {
        ""
    }
}

fn texte(g: &Groupe, nom: &str) -> String {
    g.get(nom).and_then(|v| v.first()).cloned().unwrap_or_default()
}

fn travaux(groupes: &[Groupe], imprimantes: &[Groupe]) -> Vec<Travail> {
    let un = |g: &Groupe| {
        let imprimante = texte(g, "job-printer-uri").rsplit('/').next().unwrap_or_default().to_owned();
        let raisons = |g: &Groupe, nom: &str| g.get(nom).cloned().unwrap_or_default();
        let sienne = imprimantes.iter().find(|p| texte(p, "printer-name") == imprimante);
        let mut tout = sienne.map(|p| raisons(p, "printer-state-reasons")).unwrap_or_default();
        tout.extend(raisons(g, "job-state-reasons"));
        Travail {
            numero: texte(g, "job-id"),
            nom: texte(g, "job-name"),
            imprimante,
            cause: cause(&tout),
            pages: texte(g, "job-impressions-completed").parse().unwrap_or(0),
        }
    };
    groupes.iter().map(un).filter(|t| !t.numero.is_empty()).collect()
}

/// Les langages que l'imprimante annonce, `CMD:` ou `COMMAND SET:`, et le pilote libre livré avec CUPS qui les écrit.
fn pilote(identite: &str) -> Option<&'static str> {
    let champ = |c: &str| {
        let (cle, valeur) = c.split_once(':')?;
        ["CMD", "COMMAND SET"].contains(&cle.trim()).then(|| valeur.to_uppercase())
    };
    let langages = identite.split(';').find_map(champ)?;
    let parle = |f: fn(&str) -> bool| langages.split(',').any(|l| f(l.trim()));
    if parle(|l| l.starts_with("POSTSCRIPT") || l == "PS" || l.starts_with("BR-SCRIPT")) {
        Some("drv:///sample.drv/generic.ppd")
    } else if parle(|l| l == "PCL" || l.starts_with("PCL5") || l == "PCL6" || l == "PCL 6") {
        Some("drv:///sample.drv/generpcl.ppd")
    } else {
        // PCL3GUI, GDI, CAPT, UFR : le langage d'un seul fabricant.
        None
    }
}

/// `lpinfo -l -v` : l'adresse USB de la machine. Rien si deux machines pareilles sont branchées.
fn adresse(liste: &str, identite: &str) -> Option<String> {
    let siennes = liste.split("Device: ").filter_map(|appareil| {
        let champ = |cle: &str| appareil.lines().find_map(|l| l.trim().strip_prefix(cle)).map(str::trim);
        let uri = champ("uri = ")?;
        (uri.starts_with("usb://") && champ("device-id = ")? == identite).then(|| uri.to_owned())
    });
    let toutes: Vec<String> = siennes.collect();
    <[String; 1]>::try_from(toutes).ok().map(|[seule]| seule)
}

fn file(modele: &str) -> String {
    modele.chars().map(|c| if c.is_ascii_alphanumeric() { c } else { '_' }).collect()
}

fn preparer(m: &Muette) -> Result<(), String> {
    let pilote = m.pilote.ok_or("aucun pilote")?;
    let liste = Outil::Lpinfo.lire(&["-l", "-v"]).ok_or("liste refusée")?;
    let uri = adresse(&liste, &m.identite).ok_or("adresse introuvable")?;
    let nom = file(&m.modele);
    Outil::Lpadmin.faire(&["-p", &nom, "-E", "-v", &uri, "-m", pilote, "-o", "PageSize=A4"])
}

/// IMP-002 : la classe 7 est une imprimante, le protocole 4 celui qui se passe de pilote.
fn muettes(racine: &Path) -> Vec<Muette> {
    let lire = |p: PathBuf| std::fs::read_to_string(p).unwrap_or_default().trim().to_owned();
    let dossiers = || std::fs::read_dir(racine).into_iter().flatten().flatten();
    let mut toutes = Vec::new();
    for appareil in dossiers() {
        let nom = appareil.file_name().to_string_lossy().into_owned();
        let fonctions: Vec<PathBuf> = dossiers()
            .filter(|f| f.file_name().to_string_lossy().starts_with(&format!("{nom}:")))
            .map(|f| f.path())
            .filter(|f| lire(f.join("bInterfaceClass")) == "07")
            .collect();
        if !fonctions.is_empty() && fonctions.iter().all(|f| lire(f.join("bInterfaceProtocol")) != "04") {
            let mots = [lire(appareil.path().join("manufacturer")), lire(appareil.path().join("product"))];
            let identite = fonctions.iter().map(|f| lire(f.join("ieee1284_id"))).find(|i| !i.is_empty());
            let identite = identite.unwrap_or_default();
            let (modele, pilote) = (mots.join(" ").trim().to_owned(), pilote(&identite));
            toutes.push(Muette { modele, identite, pilote });
        }
    }
    toutes.sort();
    toutes
}

pub(crate) fn cups(mut outil: Command, mots: &[&str]) -> Result<String, String> {
    outil.env_clear().env("LC_ALL", "C.UTF-8").args(mots);
    for nom in ["HOME", "USER"] {
        outil.env(nom, std::env::var_os(nom).unwrap_or_default());
    }
    let issue = outil.output().map_err(|e| e.to_string())?;
    if issue.status.success() {
        Ok(String::from_utf8_lossy(&issue.stdout).trim().to_owned())
    } else {
        Err(String::from_utf8_lossy(&issue.stderr).trim().to_owned())
    }
}

pub(crate) fn lpstat(mots: &[&str]) -> String {
    cups(Command::new("/usr/bin/lpstat"), mots).unwrap_or_default()
}

pub(crate) fn habituelle() -> String {
    lpstat(&["-d"]).split_once(": ").map(|(_, n)| n.to_owned()).unwrap_or_default()
}

/// `lpstat -l -e` : le nom, le genre, puis les adresses. Elles portent l'identité de la machine. Présente mais sans
/// adresse, elle rend un texte vide : on ne sait pas qui elle est.
fn identite(liste: &str, nom: &str) -> Option<String> {
    let ligne = liste.lines().find(|l| l.split_whitespace().next() == Some(nom))?;
    let adresses: Vec<&str> = ligne.split_whitespace().skip(2).collect();
    let numero = adresses.iter().find_map(|a| a.split_once("uuid=")).map(|(_, u)| u.to_owned());
    Some(numero.unwrap_or_else(|| adresses.join(" ")))
}

/// Qui elle est maintenant. `None` : partie, ou muette sur ce point.
pub(crate) fn connue(nom: &str) -> Option<String> {
    identite(&lpstat(&["-l", "-e"]), nom).filter(|q| !q.is_empty())
}

/// Les imprimantes présentes, avec leur identité, et le rang de l'habituelle si c'est bien elle.
pub(crate) fn presentes() -> (Vec<(String, Option<String>)>, Option<usize>) {
    let liste = lpstat(&["-l", "-e"]);
    let note = std::fs::read_to_string(abib_machine::configuration().join(HABITUELLE)).unwrap_or_default();
    ranger(&liste, &habituelle(), &note)
}

fn ranger(liste: &str, habituelle: &str, note: &str) -> (Vec<(String, Option<String>)>, Option<usize>) {
    let noms = liste.lines().filter_map(|l| l.split_whitespace().next());
    let toutes: Vec<_> = noms.map(|n| (n.to_owned(), identite(liste, n).filter(|q| !q.is_empty()))).collect();
    let mut lignes = note.lines();
    let (notee, qui) = (lignes.next().unwrap_or_default(), lignes.next().filter(|q| !q.is_empty()));
    let elle = |(n, q): &(String, Option<String>)| {
        n == habituelle && n == notee && qui.is_some() && q.as_deref() == qui
    };
    let ici = toutes.iter().position(elle);
    (toutes, ici)
}

fn choisir(nom: &str) -> Result<(), String> {
    // Le nom vient de CUPS. Il ne peut pas passer pour une option.
    if nom.starts_with('-') {
        return Err("imprimante inconnue".into());
    }
    // Sans identité, une autre du même nom prendrait sa place un jour (IMP-007).
    let qui = connue(nom).ok_or("identité illisible")?;
    // A4 et ajusté à la feuille, pour un document au format américain aussi (IMP-005).
    let mots = ["-d", nom, "-o", "print-scaling=auto-fit"];
    cups(Command::new("/usr/bin/lpoptions"), &mots)?;
    abib_etat::ecrire(&abib_machine::configuration().join(HABITUELLE), format!("{nom}\n{qui}\n").as_bytes())
        .map_err(|e| e.to_string())
}

/// Lancé à chaque réseau rejoint, même quand NetworkManager y revient seul. Une autre imprimante du même nom ne reçoit rien sans accord (IMP-007).
pub(crate) fn verifier() {
    // Le réseau est là : le dernier refus du Wi-Fi n'explique plus rien (DIA-S1).
    if let Some(passage) = std::env::var_os("XDG_RUNTIME_DIR") {
        abib_etat::oter(PathBuf::from(passage).join("abib-wifi-rate"));
    }
    std::thread::sleep(Duration::from_secs(8));
    let Ok(note) = std::fs::read_to_string(abib_machine::configuration().join(HABITUELLE)) else { return };
    let mut lignes = note.lines();
    let (Some(nom), Some(qui)) = (lignes.next(), lignes.next()) else { return };
    let Some(ici) = identite(&lpstat(&["-l", "-e"]), nom) else { return };
    if (!qui.is_empty() && ici == qui) || habituelle() != nom {
        return;
    }
    let fichier = PathBuf::from(std::env::var_os("HOME").unwrap_or_default()).join(".cups/lpoptions");
    let Ok(options) = std::fs::read_to_string(&fichier) else { return };
    let sans = options.replace(&format!("Default {nom}"), &format!("Dest {nom}"));
    if let Err(e) = abib_etat::ecrire(&fichier, sans.as_bytes()) {
        eprintln!("imprimante : {e}");
        return;
    }
    let mots = [("nom", nom.replace('_', " ").into())];
    crate::noter(
        "avis d'imprimante",
        crate::services::aviser(&dire("autre"), &textes().dire("autre-dit", &mots)),
    );
}

fn relever() -> Releve {
    let voulus = ["printer-name", "printer-state-reasons"];
    let connues = ipp::demander(ipp::IMPRIMANTES, &voulus).unwrap_or_default();
    let voulus = ["job-id", "job-name", "job-printer-uri", "job-state-reasons", "job-impressions-completed"];
    let attente = ipp::demander(ipp::TRAVAUX, &voulus).unwrap_or_default();
    let ici = habituelle();
    let etat = |nom: &str| {
        let sienne = connues.iter().find(|p| texte(p, "printer-name") == nom);
        sienne.and_then(|p| p.get("printer-state-reasons")).map_or("", |r| cause(r))
    };
    let liste = lpstat(&["-e"]);
    let mut imprimantes: Vec<_> = liste.lines().map(|n| (n.to_owned(), n == ici, etat(n))).collect();
    imprimantes.sort_by_key(|(_, ici, _)| !ici);
    let mut muettes = muettes(Path::new("/sys/bus/usb/devices"));
    muettes.retain(|m| !liste.lines().any(|n| n == file(&m.modele)));
    Releve { travaux: travaux(&attente, &connues), imprimantes, muettes }
}

/// IMP-S3 : la page coincée ressort, les précédentes non. L'imprimante repart en dernier : relancée avant, elle
/// reprendrait tout le document.
fn reprendre(t: &Travail) -> Result<(), String> {
    let lp =
        |mots: &[&str]| cups(Command::new("/usr/bin/lp"), &[&["-i", &*t.numero], mots].concat()).map(drop);
    // Refusé quand il est déjà parti vers la machine : elle reprend alors d'elle-même, à sa page.
    let retenu = lp(&["-H", "hold"]).is_ok();
    if retenu && t.pages > 0 {
        lp(&["-P", &format!("{}-", t.pages + 1)])?;
    }
    Outil::Cupsenable.faire(&[&t.imprimante])?;
    if retenu { lp(&["-H", "resume"]) } else { Ok(()) }
}

fn documents() -> PathBuf {
    let dirs =
        std::fs::read_to_string(abib_machine::configuration().join("user-dirs.dirs")).unwrap_or_default();
    let maison = std::env::var("HOME").unwrap_or_default();
    let ligne = dirs.lines().find_map(|l| l.strip_prefix("XDG_DOCUMENTS_DIR="));
    let lieu = ligne.map(|l| l.trim_matches('"').replace("$HOME", &maison));
    lieu.map(PathBuf::from).filter(|d| d.is_dir()).unwrap_or_else(|| maison.into())
}

impl Impression {
    pub(crate) fn suivre(voix: &Dire<Message>) {
        let voix = voix.clone();
        std::thread::spawn(move || {
            for _ in 0..60 {
                voix.dire(Message::Impression(Reponse::Lu(relever())));
                std::thread::sleep(Duration::from_secs(3));
            }
        });
    }

    pub(crate) fn annonce(&self) -> &str {
        &self.mot
    }

    pub(crate) fn habituelle(&self) -> Option<String> {
        self.releve.imprimantes.iter().find(|(_, ici, _)| *ici).map(|(n, ..)| n.replace('_', " "))
    }

    pub(crate) fn page(&self, page: &mut Page<Quoi>) {
        let t = textes();
        if !self.mot.is_empty() {
            page.erreur(&self.mot);
        }
        for (nom, ici, cause) in &self.releve.imprimantes {
            let detail = match (*cause, ici) {
                ("", true) => dire("ici"),
                ("", false) => dire("choisir"),
                (cause, _) => dire(cause),
            };
            page.rangee(
                &nom.replace('_', " "),
                &detail,
                "",
                *ici,
                (!ici).then(|| Quoi::Choisir(nom.clone())),
            );
        }
        if self.releve.imprimantes.is_empty() && self.lu {
            page.note(&dire("vide"));
        }
        for (i, m) in self.releve.muettes.iter().enumerate() {
            let modele = [("modele", m.modele.clone().into())];
            if m.pilote.is_some() {
                page.rangee(&t.dire("ancienne", &modele), "", "", false, None);
                page.note(&dire("ancienne-dit"));
                page.boutons([(dire("preparer"), Bouton::Simple, Quoi::Preparer(i))]);
            } else {
                page.rangee(&t.dire("muette", &modele), "", "", false, None);
                page.note(&dire("muette-dit"));
            }
        }
        if !self.releve.travaux.is_empty() {
            page.section(&dire("attente"));
        }
        for travail in &self.releve.travaux {
            let sorties = [("n", travail.pages.into())];
            let detail = match travail.cause {
                "" => t.dire("avance", &sorties),
                cause => format!("{} {}", dire(cause), dire(&format!("{cause}-faire"))),
            };
            page.rangee(&travail.nom, &detail, "", false, None);
            let mut boutons = vec![(dire("annuler"), Bouton::Simple, Quoi::Annuler(travail.numero.clone()))];
            if !travail.cause.is_empty() {
                let mot = if travail.pages > 0 {
                    t.dire("reprendre-a", &[("n", (travail.pages + 1).into())])
                } else {
                    dire("reprendre")
                };
                boutons.insert(0, (mot, Bouton::Principal, Quoi::Reprendre(travail.numero.clone())));
            }
            page.boutons(boutons);
        }
        self.numerisation(page);
    }

    fn numerisation(&self, page: &mut Page<Quoi>) {
        let t = textes();
        page.section(&dire("numeriser"));
        if let Some(fait) = &self.fait {
            let mot = |n: Option<&std::ffi::OsStr>| n.unwrap_or_default().to_string_lossy().into_owned();
            let (nom, dossier) = (mot(fait.file_name()), mot(fait.parent().and_then(Path::file_name)));
            page.texte(&t.dire("fait", &[("nom", nom.into()), ("dossier", dossier.into())]));
            page.boutons([(dire("voir"), Bouton::Simple, Quoi::Voir)]);
        }
        if self.travaille {
            return page.note(&dire(if self.scanners.is_none() { "cherche" } else { "lecture" }));
        }
        let Some(scanners) = &self.scanners else {
            return page.boutons([(dire("numeriser-ici"), Bouton::Simple, Quoi::Chercher)]);
        };
        if scanners.is_empty() {
            page.note(&dire("sans-scanner"));
            return page.boutons([(dire("chercher-encore"), Bouton::Simple, Quoi::Chercher)]);
        }
        let n = u32::try_from(self.pages.len()).unwrap_or(0);
        if n > 0 {
            page.texte(&t.dire("lues", &[("n", n.into())]));
        }
        for (i, scanner) in scanners.iter().enumerate() {
            page.rangee(&scanner.nom, &dire("poser"), "", false, None);
            let mot = dire(if n == 0 { "une-page" } else { "page-suivante" });
            let mut boutons = vec![(mot, Bouton::Simple, Quoi::Page(i))];
            if scanner.chargeur.is_some() {
                boutons.push((dire("chargeur"), Bouton::Simple, Quoi::Chargeur(i)));
            }
            page.boutons(boutons);
        }
        if n > 0 {
            page.boutons([
                (dire("enregistrer"), Bouton::Principal, Quoi::Enregistrer),
                (dire("jeter"), Bouton::Simple, Quoi::Jeter),
            ]);
        }
    }

    pub(crate) fn geste(&mut self, quoi: Quoi, geste: &Geste, voix: &Dire<Message>) -> Suite<Quoi> {
        if *geste != Geste::Toucher || self.travaille {
            return Suite::Rien;
        }
        self.mot.clear();
        let voix = voix.clone();
        let relire = move |issue: Result<(), String>, rate, voix: &Dire<Message>| {
            if let Err(e) = issue {
                eprintln!("impression : {e}");
                voix.dire(Message::Impression(Reponse::Rate(rate)));
            }
            voix.dire(Message::Impression(Reponse::Lu(relever())));
        };
        match quoi {
            Quoi::Choisir(nom) => {
                std::thread::spawn(move || relire(choisir(&nom), "rate-choix", &voix));
            }
            Quoi::Preparer(i) => {
                let Some(muette) = self.releve.muettes.get(i).cloned() else { return Suite::Rien };
                std::thread::spawn(move || relire(preparer(&muette), "rate-preparer", &voix));
            }
            Quoi::Annuler(numero) => {
                std::thread::spawn(move || {
                    let issue = cups(Command::new("/usr/bin/cancel"), &[&numero]).map(drop);
                    relire(issue, "rate-annuler", &voix);
                });
            }
            Quoi::Reprendre(numero) => {
                let Some(travail) = self.releve.travaux.iter().find(|t| t.numero == numero).cloned() else {
                    return Suite::Rien;
                };
                std::thread::spawn(move || relire(reprendre(&travail), "rate-reprendre", &voix));
            }
            Quoi::Chercher => {
                (self.travaille, self.scanners, self.fait) = (true, None, None);
                std::thread::spawn(move || {
                    voix.dire(Message::Impression(Reponse::Scanners(numeriser::chercher())));
                });
            }
            Quoi::Page(i) | Quoi::Chargeur(i) => {
                let Some(scanner) = self.scanners.iter().flatten().nth(i).cloned() else {
                    return Suite::Rien;
                };
                (self.travaille, self.fait) = (true, None);
                let tout = matches!(quoi, Quoi::Chargeur(_));
                std::thread::spawn(move || {
                    let reponse = match numeriser::lire(&scanner, tout) {
                        Ok((pages, arretee)) => Reponse::Pages(pages, arretee),
                        Err(e) => {
                            eprintln!("numérisation : {e}");
                            Reponse::Rate("rate-lecture")
                        }
                    };
                    voix.dire(Message::Impression(reponse));
                });
            }
            Quoi::Enregistrer => {
                let base = chrono::Local::now().format(&dire("nom-du-fichier")).to_string();
                match numeriser::enregistrer(&self.pages, &documents(), &base) {
                    Ok(fait) => return self.recevoir(Reponse::Fait(fait)),
                    Err(e) => {
                        eprintln!("numérisation : {e}");
                        self.mot = dire("rate-enregistrer");
                    }
                }
            }
            Quoi::Jeter => {
                numeriser::oublier(&self.pages);
                self.pages.clear();
            }
            Quoi::Voir => {
                if let Some(dossier) = self.fait.as_deref().and_then(Path::parent) {
                    crate::machine::ouvrir_dossier(dossier);
                }
            }
        }
        Suite::Rien
    }

    pub(crate) fn recevoir(&mut self, reponse: Reponse) -> Suite<Quoi> {
        match reponse {
            Reponse::Lu(releve) => (self.releve, self.lu) = (releve, true),
            Reponse::Scanners(s) => {
                let suite = if s.is_empty() { Quoi::Chercher } else { Quoi::Page(0) };
                (self.scanners, self.travaille) = (Some(s), false);
                return Suite::Tenir(suite);
            }
            Reponse::Pages(p, arretee) => {
                if arretee {
                    self.mot = dire("lecture-arretee");
                }
                self.pages.extend(p);
                self.travaille = false;
                return Suite::Tenir(Quoi::Page(0));
            }
            Reponse::Fait(fait) => {
                self.pages.clear();
                self.fait = Some(fait);
                return Suite::Tenir(Quoi::Voir);
            }
            Reponse::Rate(cle) => (self.mot, self.travaille) = (dire(cle), false),
        }
        Suite::Rien
    }
}

#[cfg(test)]
mod essais {
    use super::*;

    #[test]
    fn imp_s3_la_cause_est_nommee() {
        let c = |r: &[&str]| cause(&r.iter().map(|r| (*r).to_owned()).collect::<Vec<_>>());
        assert_eq!(c(&["none"]), "");
        assert_eq!(c(&["toner-low-warning"]), "", "prévenir n'est pas bloquer");
        assert_eq!(c(&["paused", "media-jam-error"]), "bourrage", "la vraie cause avant l'arrêt");
        assert_eq!(c(&["media-empty-error"]), "papier");
        assert_eq!(c(&["offline-report"]), "");
        assert_eq!(c(&["document-format-error"]), "format");
    }

    #[test]
    fn imp_002_un_pilote_libre_est_nomme_ou_son_absence() {
        let ps = Some("drv:///sample.drv/generic.ppd");
        assert_eq!(pilote("MFG:HP;MDL:LaserJet 2300;CMD:PJL,PCL,PCLXL,POSTSCRIPT;"), ps);
        assert_eq!(pilote("COMMAND SET:PCL5e,PJL;"), Some("drv:///sample.drv/generpcl.ppd"));
        assert_eq!(pilote("MFG:HP;CMD:LDL,MLC,PCL3GUI,PJL;"), None);
        assert_eq!(pilote("MFG:Canon;CMD:CAPT;"), None);
        assert_eq!(pilote(""), None);
        let ici = std::env::temp_dir().join(format!("abib-usb-{}", std::process::id()));
        let (appareil, fonction) = (ici.join("1-2"), ici.join("1-2:1.0"));
        for d in [&appareil, &fonction] {
            std::fs::create_dir_all(d).unwrap();
        }
        std::fs::write(appareil.join("manufacturer"), "HP\n").unwrap();
        std::fs::write(appareil.join("product"), "LaserJet 1200\n").unwrap();
        std::fs::write(fonction.join("bInterfaceClass"), "07\n").unwrap();
        std::fs::write(fonction.join("bInterfaceProtocol"), "02\n").unwrap();
        std::fs::write(fonction.join("ieee1284_id"), "MFG:HP;CMD:PCL;\n").unwrap();
        let vues = muettes(&ici);
        std::fs::remove_dir_all(ici).unwrap();
        assert_eq!((vues.len(), &*vues[0].modele, vues[0].pilote.is_some()), (1, "HP LaserJet 1200", true));
        let une = "Device: uri = usb://HP/LaserJet%201200?serial=1\n  class = direct\n  device-id = MFG:HP;CMD:PCL;\n";
        assert_eq!(adresse(une, &vues[0].identite).unwrap(), "usb://HP/LaserJet%201200?serial=1");
        assert_eq!(adresse(&une.repeat(2), &vues[0].identite), None, "deux pareilles : aucune au hasard");
        assert_eq!(adresse(&une.replace("usb:", "ipp:"), &vues[0].identite), None);
    }

    #[test]
    fn imp_007_la_meme_ailleurs_n_est_pas_la_meme() {
        let liste = "Bureau network none ipps://Bureau._ipps._tcp.local/cups?uuid=aaa\nAutre permanent ipp://localhost/printers/Autre ipp://192.0.2.4/ipp/print";
        assert_eq!(identite(liste, "Bureau").unwrap(), "aaa");
        assert_eq!(
            identite(liste, "Autre").unwrap(),
            "ipp://localhost/printers/Autre ipp://192.0.2.4/ipp/print"
        );
        assert_eq!(identite(liste, "Bur"), None);
        let rang = |note: &str| ranger(liste, "Bureau", note).1;
        assert_eq!(rang("Bureau\naaa\n"), Some(0));
        assert_eq!(rang("Bureau\nbbb\n"), None, "une autre machine, le même nom");
        assert_eq!(rang("Bureau\n\n"), None, "une identité jamais lue ne prouve rien");
        assert_eq!(rang(""), None);
    }
}

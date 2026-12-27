// SPDX-License-Identifier: GPL-3.0-or-later
//! « Applications et accès » : ce qui est ouvert, ce qui est installé, et la fiche de chacune (APP, ISO, MIG-005).
use std::collections::BTreeMap;
use std::path::PathBuf;

use abib_widgets::page::{Bouton, Controle, Ligne};
use abib_widgets::{Dire, Geste, Page, Suite};

use crate::flatpak::{self, Application, Ouverte};
use crate::origine::{self, Avancee};
use crate::ouvrir;
use crate::reglages::Message;
use crate::windows::{self, Windows};

abib_textes::textes!("applications");

/// Un nom que l'on cherche, et son identifiant sur Flathub (APP-008).
const EQUIVALENTS: [(&str, &str, &str); 19] = [
    ("vlc", "VLC", "org.videolan.VLC"),
    ("chrome", "Google Chrome", "com.google.Chrome"),
    ("googlechrome", "Google Chrome", "com.google.Chrome"),
    ("spotify", "Spotify", "com.spotify.Client"),
    ("discord", "Discord", "com.discordapp.Discord"),
    ("zoom", "Zoom", "us.zoom.Zoom"),
    ("vscode", "Visual Studio Code", "com.visualstudio.code"),
    ("code_", "Visual Studio Code", "com.visualstudio.code"),
    ("gimp", "GIMP", "org.gimp.GIMP"),
    ("obs-studio", "OBS Studio", "com.obsproject.Studio"),
    ("steam", "Steam", "com.valvesoftware.Steam"),
    ("telegram", "Telegram", "org.telegram.desktop"),
    ("audacity", "Audacity", "org.audacityteam.Audacity"),
    ("inkscape", "Inkscape", "org.inkscape.Inkscape"),
    ("krita", "Krita", "org.kde.krita"),
    ("blender", "Blender", "org.blender.Blender"),
    ("signal", "Signal", "org.signal.Signal"),
    ("firefox", "Firefox", "org.mozilla.firefox"),
    ("libreoffice", "LibreOffice", "org.libreoffice.LibreOffice"),
];

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum Quoi {
    Fiche(String),
    Acces(String),
    Accepter,
    Oublier,
    /// Tous les accès d'une application que l'on n'ouvre plus.
    Couper,
    Fermer,
    FermerOui,
    Retirer,
    Garder,
    Effacer,
    Renoncer,
    Retour,
    Boutique(String),
    /// Les applications d'origine encore attendues.
    Attendre,
    Reprendre,
    Windows(windows::Quoi),
}

#[derive(Clone, Debug)]
pub(crate) enum Reponse {
    Lues(Result<Vec<Application>, String>),
    /// La clé du mot, puis réussite.
    Fait(&'static str, bool),
    Retiree(String),
    Origine(Option<Avancee>),
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
enum Demande {
    #[default]
    Rien,
    Fermer,
    Retirer,
}

#[derive(Debug, Default)]
pub(crate) struct Applis {
    lues: Option<Vec<Application>>,
    noms: BTreeMap<String, String>,
    fiche: Option<String>,
    /// Un fichier fait pour un autre système.
    etranger: Option<PathBuf>,
    /// Un fichier que rien n'ouvre : son nom, et ce qu'il est.
    sans_app: Option<(String, Option<&'static ouvrir::Genre>)>,
    windows: Windows,
    origine: Option<Avancee>,
    demande: Demande,
    attend: bool,
    mot: String,
    rate: bool,
}

/// Trois mois sans l'ouvrir : ses accès ne servent plus à personne (ISO-005).
const INUTILE: u64 = 90;

fn dire(cle: &str) -> String {
    textes().dire(cle, &[])
}

/// Le genre d'un fichier d'ailleurs, d'après sa fin.
fn genre(nom: &str) -> &'static str {
    match nom.rsplit('.').next().unwrap_or_default().to_lowercase().as_str() {
        "deb" => "etranger-deb",
        "rpm" => "etranger-rpm",
        "apk" => "etranger-apk",
        "appimage" => "etranger-appimage",
        _ => "etranger-exe",
    }
}

fn equivalent(nom: &str) -> Option<(&'static str, &'static str)> {
    let nom = nom.to_lowercase();
    // Un début de mot : « barcode_reader » n'est pas « code_ ».
    let commence = |mot: &str| {
        nom.match_indices(mot).any(|(i, _)| !nom.get(..i).is_some_and(|a| a.ends_with(char::is_alphanumeric)))
    };
    EQUIVALENTS.iter().find(|(debut, ..)| commence(debut)).map(|(_, n, id)| (*n, *id))
}

fn travailler(voix: &Dire<Message>, faire: impl FnOnce() -> Reponse + Send + 'static) {
    let voix = voix.clone();
    std::thread::spawn(move || {
        voix.dire(Message::Applis(faire()));
        // La liste dit toujours l'état réel, réussite ou non.
        voix.dire(Message::Applis(Reponse::Lues(flatpak::lire())));
    });
}

impl Applis {
    pub(crate) fn nouvelles(etranger: Option<&str>, sans_app: Option<&str>) -> Self {
        let anglais = abib_textes::Langue::du_systeme() == abib_textes::Langue::Anglais;
        Self {
            noms: crate::machine::applications(anglais),
            etranger: etranger.and_then(|c| std::path::absolute(c).ok()),
            sans_app: sans_app.map(|c| {
                let chemin = std::path::absolute(c).unwrap_or_else(|_| PathBuf::from(c));
                let nom = chemin.file_name().unwrap_or_default().to_string_lossy().into_owned();
                (nom, ouvrir::type_de(&chemin).and_then(|t| ouvrir::genre(&t)))
            }),
            ..Self::default()
        }
    }

    pub(crate) fn lire(voix: &Dire<Message>) {
        let voix = voix.clone();
        Windows::lire(&voix);
        origine::suivre(&voix);
        std::thread::spawn(move || voix.dire(Message::Applis(Reponse::Lues(flatpak::lire()))));
    }

    pub(crate) fn occupe(&self) -> bool {
        self.fiche.is_some() || self.etranger.is_some() || self.sans_app.is_some() || self.windows.occupe()
    }

    pub(crate) fn lieu(&self) -> usize {
        if self.windows.occupe() {
            return 5;
        }
        if self.sans_app.is_some() {
            return 6;
        }
        match (&self.etranger, &self.fiche, self.demande) {
            (Some(_), ..) => 1,
            (_, None, _) => 0,
            (_, _, Demande::Rien) => 2,
            (_, _, Demande::Fermer) => 3,
            (_, _, Demande::Retirer) => 4,
        }
    }

    pub(crate) fn annonce(&self) -> &str {
        if self.mot.is_empty() { self.windows.annonce() } else { &self.mot }
    }

    pub(crate) fn windows(&mut self, reponse: windows::Reponse) {
        self.windows.recevoir(reponse);
    }

    fn nom(&self, id: &str) -> String {
        let lue = self.lues.iter().flatten().find(|a| a.id == id).map(|a| a.nom.clone());
        lue.or_else(|| self.noms.get(id).cloned()).unwrap_or_else(|| id.to_owned())
    }

    /// Ce qui a un nom dans le menu. Un service de fond lancé comme une application n'intéresse personne.
    fn montrees<'a>(&'a self, ouvertes: &'a [Ouverte]) -> impl Iterator<Item = &'a Ouverte> {
        let connue = |id: &str| self.noms.contains_key(id) || self.lues.iter().flatten().any(|a| a.id == id);
        ouvertes.iter().filter(move |(id, ..)| connue(id))
    }

    /// Les deux listes, en tête de la rubrique.
    pub(crate) fn liste(&self, page: &mut Page<Quoi>, ouvertes: &[Ouverte]) {
        let t = textes();
        self.mot(page);
        if let Some(avancee) = &self.origine {
            avancee.montrer(page, Quoi::Attendre, Quoi::Reprendre);
        }
        page.section(&dire("ouvertes"));
        let mut vide = true;
        for (id, _, memoire) in self.montrees(ouvertes) {
            vide = false;
            page.rangee(&self.nom(id), "", &t.taille(*memoire), false, Some(Quoi::Fiche(id.clone())));
        }
        if vide {
            page.note(&dire("ouvertes-aucune"));
        }
        page.dans(Quoi::Windows, |p| self.windows.liste(p));
        page.section(&dire("installees"));
        match &self.lues {
            None => page.progres(None, &dire("lecture")),
            Some(l) if l.is_empty() => page.note(&dire("installees-aucune")),
            Some(l) => {
                for a in l {
                    let detail = if !a.en_plus.is_empty() {
                        dire("attend-accord")
                    } else if a.finie.is_some() {
                        dire("finie")
                    } else if !inutiles(a).is_empty() {
                        dire("inutilisee")
                    } else {
                        a.version.clone()
                    };
                    page.rangee(&a.nom, &detail, &t.taille(a.taille), false, Some(Quoi::Fiche(a.id.clone())));
                }
            }
        }
    }

    fn mot(&self, page: &mut Page<Quoi>) {
        if !self.mot.is_empty() {
            if self.rate { page.erreur(&self.mot) } else { page.note(&self.mot) }
        }
    }

    pub(crate) fn page(&self, page: &mut Page<Quoi>, ouvertes: &[Ouverte]) {
        if self.windows.occupe() {
            return page.dans(Quoi::Windows, |p| self.windows.page(p));
        }
        if let Some(fichier) = &self.etranger {
            let nom = fichier.file_name().unwrap_or_default().to_string_lossy();
            if windows::est(&nom) {
                return page.dans(Quoi::Windows, |p| self.windows.fichier(p, &nom, equivalent(&nom)));
            }
            return page_etrangere(page, &nom);
        }
        if let Some((nom, genre)) = &self.sans_app {
            return page_sans_app(page, nom, *genre);
        }
        let Some(id) = &self.fiche else { return };
        let t = textes();
        let lue = self.lues.iter().flatten().find(|a| a.id == *id);
        let ouverte = ouvertes.iter().find(|(o, ..)| o == id);
        let sous = match lue {
            Some(a) if a.version.is_empty() => t.taille(a.taille),
            Some(a) => t.dire(
                "fiche-sous",
                &[("version", a.version.clone().into()), ("taille", t.taille(a.taille).into())],
            ),
            None => dire("du-systeme"),
        };
        page.tete(&self.nom(id), &sous);
        self.mot(page);
        if let Some(raison) = lue.and_then(|a| a.finie.as_ref()) {
            page.erreur(&dire("finie-dit"));
            page.note(raison);
        }
        if let Some(a) = lue.filter(|a| !a.en_plus.is_empty()) {
            page.section(&dire("en-plus"));
            page.note(&dire(if a.posee { "en-plus-coupe" } else { "en-plus-dit" }));
            for acces in &a.en_plus {
                match flatpak::phrase(acces) {
                    Some((_, cle)) => page.texte(&phrase(cle, acces)),
                    // Même un accès anodin se dit quand il est neuf.
                    None => page.texte(&t.dire("acces-technique", &[("nom", acces.clone().into())])),
                }
            }
            let mot = if a.posee { "accepter-acces" } else { "accepter" };
            page.boutons([(dire(mot), Bouton::Principal, Quoi::Accepter)]);
        }
        if let Some((_, unites, memoire)) = ouverte {
            page.section(&dire("ouverte"));
            page.note(&t.dire("ouverte-dit", &[("taille", t.taille(*memoire).into())]));
            if self.demande == Demande::Fermer {
                page.texte(&dire("fermer-dit"));
                page.boutons([
                    (dire("fermer-oui"), Bouton::Irreversible, Quoi::FermerOui),
                    (dire("renoncer"), Bouton::Lien, Quoi::Renoncer),
                ]);
            } else if !unites.is_empty() {
                page.boutons([(dire("fermer"), Bouton::Simple, Quoi::Fermer)]);
            }
        }
        if let Some(a) = lue.filter(|a| ouverte.is_none() && !inutiles(a).is_empty()) {
            page.section(&dire("inutilisee"));
            page.note(&t.dire("inutilisee-dit", &[("jours", a.sans_ouvrir.into())]));
            page.boutons([(dire("inutilisee-couper"), Bouton::Simple, Quoi::Couper)]);
        }
        page.section(&dire("acces"));
        let Some(a) = lue else {
            page.note(&dire("acces-systeme-abib"));
            return page.boutons([(dire("retour"), Bouton::Lien, Quoi::Retour)]);
        };
        acces(page, a);
        page.section(&dire("reponses"));
        page.note(&dire("reponses-dit"));
        page.boutons([(dire("reponses-oublier"), Bouton::Simple, Quoi::Oublier)]);
        page.section(&dire("retirer-titre"));
        if self.attend {
            page.progres(None, &dire("en-cours"));
        }
        if self.demande == Demande::Retirer {
            let taille = t.taille(a.donnees);
            page.texte(&t.dire("retirer-dit", &[("taille", taille.clone().into())]));
            page.boutons([
                (dire("retirer-garder"), Bouton::Principal, Quoi::Garder),
                (
                    t.dire("retirer-effacer", &[("taille", taille.into())]),
                    Bouton::Irreversible,
                    Quoi::Effacer,
                ),
                (dire("renoncer"), Bouton::Lien, Quoi::Renoncer),
            ]);
        } else {
            page.boutons([
                (dire("retirer"), Bouton::Simple, Quoi::Retirer),
                (dire("retour"), Bouton::Lien, Quoi::Retour),
            ]);
        }
    }

    pub(crate) fn geste(
        &mut self,
        quoi: Quoi,
        geste: &Geste,
        ouvertes: &[Ouverte],
        voix: &Dire<Message>,
    ) -> Suite<Quoi> {
        if let Quoi::Windows(quoi) = quoi {
            // Quitter le fichier ouvert, ou le bac d'un programme : la liste revient.
            if quoi == windows::Quoi::Retour && !self.windows.occupe() {
                self.etranger = None;
            }
            let suite = self.windows.geste(quoi, geste, self.etranger.as_deref(), voix);
            if self.windows.occupe() {
                self.etranger = None;
            }
            return suite.vers(Quoi::Windows);
        }
        if !matches!(geste, Geste::Toucher) {
            return Suite::Rien;
        }
        let id = self.fiche.clone().unwrap_or_default();
        let lue = self.lues.iter().flatten().find(|a| a.id == id).cloned();
        self.mot.clear();
        match (quoi, lue) {
            (Quoi::Fiche(id), _) => {
                self.fiche = Some(id);
                self.demande = Demande::Rien;
            }
            (Quoi::Retour, _) => {
                self.etranger = None;
                self.sans_app = None;
                self.demande = Demande::Rien;
                if let Some(id) = self.fiche.take() {
                    return Suite::Tenir(Quoi::Fiche(id));
                }
            }
            (Quoi::Fermer, _) => {
                self.demande = Demande::Fermer;
                return Suite::Tenir(Quoi::Renoncer);
            }
            (Quoi::Retirer, _) => {
                self.demande = Demande::Retirer;
                return Suite::Tenir(Quoi::Garder);
            }
            (Quoi::Renoncer, _) => {
                let avant = std::mem::take(&mut self.demande);
                return Suite::Tenir(if avant == Demande::Fermer { Quoi::Fermer } else { Quoi::Retirer });
            }
            (Quoi::FermerOui, _) => {
                self.demande = Demande::Rien;
                let unites = ouvertes.iter().find(|(o, ..)| *o == id).map(|(_, u, _)| u.clone());
                let bien = unites.is_some_and(|u| flatpak::fermer(&u).is_ok());
                self.mot = dire(if bien { "fermee" } else { "fermer-rate" });
                self.rate = !bien;
            }
            (Quoi::Boutique(id), _) => {
                let _ =
                    std::process::Command::new("/usr/bin/xdg-open").arg(format!("appstream:{id}")).spawn();
            }
            _ if self.attend => {}
            (quoi @ (Quoi::Attendre | Quoi::Reprendre), _) => {
                let voix = voix.clone();
                std::thread::spawn(move || {
                    let reprendre = quoi == Quoi::Reprendre;
                    if origine::mener(reprendre).is_err() {
                        voix.dire(Message::Applis(Reponse::Fait("origine-rate", false)));
                    }
                });
            }
            (Quoi::Acces(acces), Some(a)) => {
                let rendre = flatpak::retire(&a, &acces);
                travailler(voix, move || match flatpak::permettre(&a.id, &acces, rendre) {
                    Ok(()) => Reponse::Fait(if rendre { "acces-rendu" } else { "acces-retire" }, true),
                    Err(_) => Reponse::Fait("acces-rate", false),
                });
            }
            (Quoi::Couper, Some(a)) => {
                travailler(voix, move || {
                    let coupes: Result<(), String> =
                        inutiles(&a).iter().try_for_each(|x| flatpak::permettre(&a.id, x, false));
                    match coupes {
                        Ok(()) => Reponse::Fait("inutilisee-coupee", true),
                        Err(_) => Reponse::Fait("acces-rate", false),
                    }
                });
            }
            (Quoi::Oublier, Some(a)) => {
                travailler(voix, move || match flatpak::oublier_les_reponses(&a.id) {
                    Ok(()) => Reponse::Fait("reponses-oubliees", true),
                    Err(_) => Reponse::Fait("reponses-rate", false),
                });
            }
            (Quoi::Accepter, Some(a)) => {
                self.attend = true;
                travailler(voix, move || match flatpak::accepter(&a) {
                    Ok(()) => Reponse::Fait("acceptee", true),
                    Err(e) if e == flatpak::DEMANDE_CHANGEE => Reponse::Fait("accepter-change", false),
                    Err(_) => Reponse::Fait("accepter-rate", false),
                });
            }
            (quoi @ (Quoi::Garder | Quoi::Effacer), Some(a)) => {
                self.attend = true;
                self.demande = Demande::Rien;
                travailler(voix, move || match flatpak::retirer(&a, quoi == Quoi::Effacer) {
                    Ok(()) => Reponse::Retiree(a.nom),
                    Err(_) => Reponse::Fait("retirer-rate", false),
                });
            }
            _ => {}
        }
        Suite::Rien
    }

    pub(crate) fn recevoir(&mut self, reponse: Reponse) {
        match reponse {
            Reponse::Lues(lues) => {
                self.attend = false;
                self.lues = Some(lues.unwrap_or_else(|e| {
                    eprintln!("applications : {e}");
                    self.mot = dire("illisibles");
                    self.rate = true;
                    Vec::new()
                }));
            }
            Reponse::Fait(cle, bien) => {
                self.mot = dire(cle);
                self.rate = !bien;
            }
            Reponse::Origine(avancee) => self.origine = avancee,
            Reponse::Retiree(nom) => {
                self.fiche = None;
                self.rate = false;
                self.mot = textes().dire("retiree", &[("nom", nom.into())]);
            }
        }
    }
}

/// Lire n'est pas modifier : la phrase le dit.
fn phrase(cle: &str, acces: &str) -> String {
    let seul = if acces.ends_with(":ro") { "oui" } else { "non" };
    textes().dire(cle, &[("seul", seul.into()), ("nom", acces.to_owned().into())])
}

/// Du plus grave au moins grave. Une phrase vaut un interrupteur, même quand deux accès disent la même chose.
fn acces(page: &mut Page<Quoi>, a: &Application) {
    let mut lignes: Vec<_> =
        a.acces.iter().filter_map(|x| flatpak::phrase(x).map(|(rang, cle)| (rang, cle, x))).collect();
    lignes.sort();
    if lignes.is_empty() {
        page.note(&dire("acces-aucun"));
    }
    for (_, cle, x) in &lignes {
        if flatpak::option(x, false).is_none() {
            // Flatpak ne sait pas le retirer d'ici : on le dit, sans interrupteur qui mentirait.
            page.texte(&phrase(cle, x));
            continue;
        }
        let permis = !flatpak::retire(a, x);
        let mot = dire(if permis { "permis" } else { "refuse" });
        let mut ligne =
            Ligne::nouvelle(phrase(cle, x), Controle::Bascule(permis, mot), Quoi::Acces((*x).clone()));
        // Le dossier exact, quand la phrase ne le dit pas ; sinon ce que coûte le retrait d'un accès grave.
        if *cle == "acces-autre-dossier" {
            // ISO-002 : une application qui voit ce dossier-là ne voit pas que ce qu'on lui donne.
            ligne.detail = x.trim_start_matches("filesystems=").to_owned();
        } else if x.as_str() == "sockets=pulseaudio" {
            ligne.detail = dire("acces-micro-dit");
        } else if flatpak::grave(x) {
            ligne.detail = dire("acces-large");
        }
        page.ligne(ligne);
    }
    // ISO-007 : même coupé, l'accès dit sur quel affichage elle a été faite.
    if ancienne(a) {
        page.note(&dire("ancienne"));
    }
    if floue(a) {
        page.note(&dire("floue"));
    }
    page.note(&dire("acces-dit"));
}

/// Les accès qu'une application oubliée garde encore, et que l'on sait couper.
fn inutiles(a: &Application) -> Vec<&String> {
    if a.sans_ouvrir < INUTILE {
        return Vec::new();
    }
    let coupable = |x: &&String| {
        flatpak::phrase(x).is_some() && flatpak::option(x, false).is_some() && !flatpak::retire(a, x)
    };
    a.acces.iter().filter(coupable).collect()
}

/// ISO-007 : deux applications X11 peuvent s'observer. `fallback-x11` ne sert que sans Wayland : ABIB en a toujours.
fn ancienne(a: &Application) -> bool {
    a.acces.contains("sockets=x11") && !flatpak::retire(a, "sockets=x11")
}

/// AFF-006 : une application qui ne connaît que X11 se fait agrandir par le bureau.
fn floue(a: &Application) -> bool {
    a.acces.contains("sockets=x11") && !a.acces.contains("sockets=wayland")
}

/// APP-007 : des choix libres, jamais un seul imposé, et rien ne s'installe d'ici.
fn page_sans_app(page: &mut Page<Quoi>, nom: &str, genre: Option<&ouvrir::Genre>) {
    page.tete(&dire("sans-app-titre"), nom);
    match genre {
        Some(genre) => {
            page.texte(&textes().dire("sans-app-dit", &[("genre", dire(genre.cle).into())]));
            for (app, id) in genre.choix {
                page.rangee(
                    app,
                    &dire("libre"),
                    &dire("voir-boutique"),
                    false,
                    Some(Quoi::Boutique((*id).into())),
                );
            }
            page.note(&dire("sans-app-apres"));
        }
        None => page.texte(&dire("sans-app-inconnu")),
    }
    page.boutons([(dire("vers-applications"), Bouton::Lien, Quoi::Retour)]);
}

fn page_etrangere(page: &mut Page<Quoi>, nom: &str) {
    page.tete(&dire("etranger-titre"), nom);
    page.texte(&dire(genre(nom)));
    let retour = (dire("vers-applications"), Bouton::Lien, Quoi::Retour);
    match equivalent(nom) {
        Some((app, id)) => {
            page.texte(&textes().dire("etranger-equivalent", &[("nom", app.into())]));
            page.boutons([(dire("voir-boutique"), Bouton::Principal, Quoi::Boutique(id.into())), retour]);
        }
        None => {
            page.note(&dire("etranger-inconnu"));
            page.boutons([retour]);
        }
    }
}

/// Le passage quotidien, lancé par une minuterie : met à jour, puis prévient de ce qui attend.
pub(crate) fn passer() {
    let attendent = match flatpak::mettre_a_jour() {
        Ok(a) => a,
        Err(e) => return eprintln!("applications : {e}"),
    };
    let lues = if attendent.is_empty() { Vec::new() } else { flatpak::lire().unwrap_or_default() };
    for id in attendent {
        let nom = lues.iter().find(|a| a.id == id).map_or(id, |a| a.nom.clone());
        let titre = textes().dire("avis-attend", &[("nom", nom.into())]);
        let issue = crate::services::aviser(&titre, &dire("avis-attend-dit"));
        if let Err(e) = issue {
            eprintln!("avis : {e}");
        }
    }
}

#[cfg(test)]
mod essais {
    use super::*;

    #[test]
    fn aff_006_seule_une_application_sans_wayland_peut_etre_floue() {
        let avec = |acces: &[&str]| Application {
            acces: acces.iter().map(|a| (*a).to_owned()).collect(),
            ..Application::default()
        };
        assert!(floue(&avec(&["sockets=x11"])));
        assert!(!floue(&avec(&["sockets=x11", "sockets=wayland"])));
        assert!(!floue(&avec(&["sockets=fallback-x11", "sockets=wayland"])));
    }

    #[test]
    fn iso_007_une_application_x11_se_signale_dans_sa_fiche() {
        let acces = |liste: &[&str]| liste.iter().map(|a| (*a).to_owned()).collect();
        let mut a =
            Application { acces: acces(&["sockets=x11", "sockets=wayland"]), ..Application::default() };
        assert!(ancienne(&a));
        a.retires = acces(&["sockets=x11"]);
        assert!(!ancienne(&a), "coupé, elle ne voit plus rien");
        a = Application { acces: acces(&["sockets=fallback-x11", "sockets=wayland"]), ..a };
        assert!(!ancienne(&a));
    }

    #[test]
    fn iso_005_trois_mois_sans_l_ouvrir_proposent_de_couper_sans_rien_couper() {
        let acces = |liste: &[&str]| liste.iter().map(|a| (*a).to_owned()).collect();
        let mut a = Application {
            id: "org.exemple.App".into(),
            acces: acces(&["shared=network", "sockets=wayland", "filesystems=home"]),
            retires: acces(&["filesystems=home"]),
            sans_ouvrir: 89,
            ..Application::default()
        };
        assert!(inutiles(&a).is_empty());
        a.sans_ouvrir = 90;
        assert_eq!(inutiles(&a), ["shared=network"], "ni Wayland, ni ce qui est déjà coupé");
        let applis =
            Applis { lues: Some(vec![a]), fiche: Some("org.exemple.App".into()), ..Applis::default() };
        let mut page = Page::nouvelle(700.0, |t, _| t.chars().count() as f64 * 8.0);
        applis.page(&mut page, &[]);
        assert!(page.pieces.iter().any(|p| p.quoi == Some(Quoi::Couper)));
        assert!(page.pieces.iter().any(|p| p.nom.contains("90")));
    }

    #[test]
    fn un_paquet_d_ailleurs_a_son_mot_et_son_equivalent() {
        assert_eq!(genre("vlc_3.0_amd64.deb"), "etranger-deb");
        assert_eq!(genre("Setup.EXE"), "etranger-exe");
        assert_eq!(equivalent("discord-0.0.99.deb").map(|e| e.1), Some("com.discordapp.Discord"));
        assert_eq!(equivalent("impots2026.exe"), None);
    }
}

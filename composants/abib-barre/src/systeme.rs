// SPDX-License-Identifier: GPL-3.0-or-later
//! Les réglages rapides de la vraie machine : lire, changer, relire. Rien n'est affiché avant d'avoir été relu.
//!
//! Aucun privilège : logind, NetworkManager, BlueZ et tuned décident eux-mêmes si la session a le droit (ARC-006).
use std::fs::{create_dir_all, read_to_string, rename, write};
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::mpsc::{Receiver, RecvTimeoutError};
use std::time::Duration;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Curseur {
    Lumiere,
    Son,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Bascule {
    Wifi,
    Bluetooth,
    Silence,
    Nuit,
    Energie,
    Calme,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Fin {
    Veille,
    Verrou,
    Redemarrer,
    Eteindre,
}

#[derive(Debug)]
pub enum Ordre {
    /// Tiroir ouvert : les changements venus d'ailleurs se voient en une seconde (REG-007).
    Suivre(bool),
    Regler(Curseur, u8),
    Basculer(Bascule),
    Finir(Fin),
    /// Un fichier ou un dossier, dans l'application qui le lit.
    Ouvrir(PathBuf),
    /// La seule demande qui sort de l'ordinateur, sur un choix explicite (REC-004).
    Web(String),
    /// Une page des Réglages, par ses mots d'ouverture.
    Reglages(Vec<String>),
    /// L'application dont une fenêtre vient de passer devant (SES-005).
    Devant(String),
    /// Le film de l'écran s'arrête et se range (AUD-007).
    FinirFilm,
}

/// `None` : la machine n'a pas ce réglage, il ne s'affiche pas.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Systeme {
    pub lumiere: Option<u8>,
    pub son: Option<(u8, bool)>,
    /// Allumé, et nom du réseau.
    pub wifi: Option<(bool, Option<String>)>,
    pub bluetooth: Option<bool>,
    pub silence: bool,
    pub nuit: bool,
    /// 0 économie, 1 équilibre, 2 puissance.
    pub energie: Option<usize>,
    pub calme: bool,
}

const PROFILS: [&str; 3] = ["power-saver", "balanced", "performance"];
const ENERGIE: [&str; 3] =
    ["net.hadess.PowerProfiles", "/net/hadess/PowerProfiles", "net.hadess.PowerProfiles"];
const RADIO: [&str; 3] = ["org.bluez", "/org/bluez/hci0", "org.bluez.Adapter1"];

/// Les seuls programmes que la Barre sait appeler.
#[derive(Clone, Copy, Debug)]
pub enum Outil {
    Busctl,
    Firefox,
    Flatpak,
    GstLaunch,
    Nmcli,
    PwCli,
    PwDump,
    Systemctl,
    SystemdRun,
    Verrouiller,
    WlCopy,
    Wpctl,
    XdgOpen,
}

impl Outil {
    pub fn commande(self) -> Command {
        match self {
            Self::Busctl => Command::new("/usr/bin/busctl"),
            Self::Firefox => Command::new("/usr/bin/firefox"),
            Self::Flatpak => Command::new("/usr/bin/flatpak"),
            Self::GstLaunch => Command::new("/usr/bin/gst-launch-1.0"),
            Self::Nmcli => Command::new("/usr/bin/nmcli"),
            Self::PwCli => Command::new("/usr/bin/pw-cli"),
            Self::PwDump => Command::new("/usr/bin/pw-dump"),
            Self::SystemdRun => Command::new("/usr/bin/systemd-run"),
            Self::Systemctl => Command::new("/usr/bin/systemctl"),
            Self::Verrouiller => Command::new("/usr/libexec/abib-verrouiller"),
            Self::WlCopy => Command::new("/usr/bin/wl-copy"),
            Self::Wpctl => Command::new("/usr/bin/wpctl"),
            Self::XdgOpen => Command::new("/usr/bin/xdg-open"),
        }
    }
}

fn sortie(outil: Outil, arguments: &[&str]) -> Option<String> {
    let issue = outil.commande().args(arguments).env("LC_ALL", "C").output().ok()?;
    issue.status.success().then(|| String::from_utf8_lossy(&issue.stdout).trim().to_owned())
}

fn faire(outil: Outil, arguments: &[&str]) {
    if sortie(outil, arguments).is_none() {
        eprintln!("réglage refusé : {outil:?} {arguments:?}");
    }
}

/// Ouvre hors de la Barre : ce qui s'ouvre a sa propre unité, comptée et coupée pour elle seule (SES-006).
fn ouvrir(quoi: &Path) {
    let suite = ["--user", "--collect", "--quiet", "--slice=app.slice", "/usr/bin/xdg-open"];
    if !Outil::SystemdRun.commande().args(suite).arg(quoi).status().is_ok_and(|s| s.success()) {
        laisser(Outil::XdgOpen.commande().arg(quoi));
    }
}

/// Une page précise des Réglages, dans sa propre unité. Son nom la distingue d'une application (ADR-091).
fn ouvrir_les_reglages(mots: &[String]) {
    let unique = std::time::UNIX_EPOCH.elapsed().map_or(0, |d| d.as_nanos());
    let unite = format!("--unit=app-io.github.abib17drame.Abib.Reglages@{unique:x}.service");
    let suite = ["--user", "--collect", "--quiet", "--slice=app.slice", &unite, "/usr/libexec/abib-reglages"];
    laisser(Outil::SystemdRun.commande().args(suite).args(mots));
}

fn marque() -> PathBuf {
    std::env::var_os("XDG_RUNTIME_DIR").map_or_else(std::env::temp_dir, PathBuf::from).join("abib-tout-coupe")
}

/// `Super+Échap` a déjà coupé une fois. Vrai jusqu'au second geste ou à la fin de la session.
pub fn marque_tout_coupe() -> bool {
    marque().exists()
}

pub fn marquer_tout_coupe(coupe: bool) {
    let issue = if coupe {
        // Le micro déjà coupé avant le geste le restera après (TEM-008).
        if marque().exists() { Ok(()) } else { std::fs::write(marque(), "") }
    } else {
        std::fs::remove_file(marque())
            .or_else(|e| if e.kind() == std::io::ErrorKind::NotFound { Ok(()) } else { Err(e) })
    };
    if let Err(erreur) = issue {
        eprintln!("tout couper : {erreur}");
    }
}

#[derive(Debug, PartialEq, Eq)]
enum Micro {
    /// PipeWire a répondu, et n'en a aucun.
    Absent,
    Present {
        muet: bool,
    },
    Inconnu,
}

/// `lu` : la réponse de `wpctl`. `objets` : tout PipeWire, demandé seulement si elle manque.
fn juger_micro(lu: Option<&str>, objets: impl FnOnce() -> Option<String>) -> Micro {
    if let Some(texte) = lu {
        return volume(texte).map_or(Micro::Inconnu, |(_, muet)| Micro::Present { muet });
    }
    let objets = objets().and_then(|t| serde_json::from_str::<Vec<serde_json::Value>>(&t).ok());
    let source = |o: &serde_json::Value| {
        let classe = o.pointer("/info/props/media.class").and_then(serde_json::Value::as_str);
        classe.is_some_and(|c| c.starts_with("Audio/Source"))
    };
    if objets.is_some_and(|o| !o.iter().any(source)) { Micro::Absent } else { Micro::Inconnu }
}

/// Vrai seulement si le micro est, relu, dans l'état voulu.
pub fn couper_micro(couper: bool) -> bool {
    const SOURCE: &str = "@DEFAULT_AUDIO_SOURCE@";
    let lire = || {
        let lu = sortie(Outil::Wpctl, &["get-volume", SOURCE]);
        juger_micro(lu.as_deref(), || sortie(Outil::PwDump, &["--no-colors"]))
    };
    let muet = match lire() {
        // Pas de micro : rien à couper, rien qui reste ouvert.
        Micro::Absent => return true,
        Micro::Present { muet } => muet,
        // Dans le doute, on tente quand même, et la relecture tranche.
        Micro::Inconnu => false,
    };
    if couper {
        if muet && std::fs::write(marque(), "micro deja muet").is_err() {
            return false;
        }
        faire(Outil::Wpctl, &["set-mute", SOURCE, "1"]);
        return lire() == Micro::Present { muet: true };
    }
    let deja = read_to_string(marque()).is_ok_and(|t| !t.is_empty());
    deja || sortie(Outil::Wpctl, &["set-mute", SOURCE, "0"]).is_some()
}

fn propriete(chemin: [&str; 3], nom: &str) -> Option<String> {
    sortie(Outil::Busctl, &["--system", "get-property", chemin[0], chemin[1], chemin[2], nom])
}

fn ecran(racine: &Path) -> Option<(String, u32, u32)> {
    let dossier = std::fs::read_dir(racine).ok()?.flatten().next()?;
    let nombre = |nom: &str| read_to_string(dossier.path().join(nom)).ok()?.trim().parse().ok();
    Some((
        dossier.file_name().to_string_lossy().into_owned(),
        nombre("brightness")?,
        nombre("max_brightness").filter(|m| *m > 0)?,
    ))
}

fn pour_cent(valeur: u32, max: u32) -> u8 {
    u8::try_from((u64::from(valeur) * 100 + u64::from(max) / 2) / u64::from(max.max(1)))
        .unwrap_or(100)
        .min(100)
}

/// « Volume: 0.45 [MUTED] ». Au-delà de 100 %, on montre 100 : le tiroir ne pousse pas le son plus haut.
fn volume(texte: &str) -> Option<(u8, bool)> {
    let part: f64 = texte.split_whitespace().nth(1)?.parse().ok()?;
    #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss, reason = "borné entre 0 et 100")]
    Some(((part * 100.0).round().clamp(0.0, 100.0) as u8, texte.contains("MUTED")))
}

fn reseau(texte: &str) -> Option<String> {
    // nmcli écrit « yes:Nom », et « \: » pour un deux-points dans le nom.
    let nom = texte.lines().find_map(|l| l.strip_prefix("yes:"))?.replace("\\:", ":").replace("\\\\", "\\");
    (!nom.is_empty()).then_some(nom)
}

fn configuration() -> PathBuf {
    std::env::var_os("XDG_CONFIG_HOME").map_or_else(
        || PathBuf::from(std::env::var_os("HOME").unwrap_or_default()).join(".config"),
        PathBuf::from,
    )
}

const SILENCE: &str = "cosmic/com.system76.CosmicNotifications/v1/do_not_disturb";
const NUIT: &str = "cosmic/com.system76.CosmicTheme.Mode/v1/is_dark";
const CALME: &str = "abib/moins-de-mouvement";

const fn mot(vrai: bool) -> &'static str {
    if vrai { "true" } else { "false" }
}

pub fn preference(chemin: &str) -> Option<String> {
    read_to_string(configuration().join(chemin)).ok()
}

fn vrai(chemin: &str) -> bool {
    read_to_string(configuration().join(chemin)).is_ok_and(|t| t.trim() == "true")
}

/// Écrit à côté puis renomme : une coupure ne laisse pas un réglage à moitié écrit (REG-008).
pub fn poser(chemin: &str, valeur: &str) {
    let chemin = configuration().join(chemin);
    let neuf = chemin.with_extension("neuf");
    let issue = chemin
        .parent()
        .map_or(Ok(()), create_dir_all)
        .and_then(|()| write(&neuf, valeur))
        .and_then(|()| rename(&neuf, &chemin));
    if let Err(erreur) = issue {
        eprintln!("réglage non écrit : {erreur}");
    }
}

impl Systeme {
    /// Lu avant la première image : la Barre ne doit pas bouger chez qui l'a refusé.
    pub fn calme() -> bool {
        vrai(CALME)
    }

    pub fn vivant() -> bool {
        preference("abib/mouvement").is_some_and(|v| v.trim() == "vivant")
    }

    pub fn lire() -> Self {
        let wifi = sortie(Outil::Nmcli, &["-t", "-f", "TYPE", "device"])
            .is_some_and(|t| t.lines().any(|l| l == "wifi"))
            .then(|| sortie(Outil::Nmcli, &["radio", "wifi"]).is_some_and(|t| t == "enabled"));
        Self {
            lumiere: ecran(Path::new("/sys/class/backlight")).map(|(_, v, max)| pour_cent(v, max)),
            son: sortie(Outil::Wpctl, &["get-volume", "@DEFAULT_AUDIO_SINK@"]).as_deref().and_then(volume),
            wifi: wifi.map(|allume| {
                let nom = allume.then(|| {
                    sortie(
                        Outil::Nmcli,
                        &["-t", "-f", "ACTIVE,SSID", "device", "wifi", "list", "--rescan", "no"],
                    )
                });
                (allume, nom.flatten().as_deref().and_then(reseau))
            }),
            bluetooth: propriete(RADIO, "Powered").map(|t| t == "b true"),
            silence: vrai(SILENCE),
            nuit: vrai(NUIT),
            energie: propriete(ENERGIE, "ActiveProfile")
                .and_then(|t| PROFILS.iter().position(|p| t.contains(p))),
            calme: Self::calme(),
        }
    }

    /// La taille du texte, 1 pour 100 %, et le contraste : les mêmes fichiers que les fenêtres.
    pub fn apparence() -> (f64, abib_jetons::Contraste) {
        use abib_jetons::Contraste;
        let taille = preference("abib/taille-du-texte").and_then(|t| t.trim().parse::<f64>().ok());
        let eleve = vrai("abib/contraste-eleve");
        (taille.unwrap_or(100.0) / 100.0, if eleve { Contraste::Eleve } else { Contraste::Normal })
    }

    /// L'ambiance et la couleur, les mêmes que celles du fond d'écran (GOU-008).
    pub fn habit() -> (abib_jetons::Matiere, abib_jetons::Teinte) {
        let lu = |chemin| preference(chemin).unwrap_or_default();
        (
            abib_jetons::Matiere::nommee(lu("abib/ambiance").trim()).unwrap_or_default(),
            abib_jetons::Teinte::nommee(lu("abib/couleur").trim()).unwrap_or_default(),
        )
    }

    /// Le fichier que montre le fond d'écran, sous le thème du moment. Une couleur unie n'en a pas.
    pub fn fond() -> Option<PathBuf> {
        let theme = if Self::nuit() { "Dark" } else { "Light" };
        let nom = format!("cosmic/com.system76.CosmicBackground.{theme}/v1/all");
        let livre = || read_to_string(Path::new("/usr/share").join(&nom)).ok();
        crate::matiere::source(&preference(&nom).or_else(livre)?)
    }

    /// Le thème choisi, sans interroger la machine.
    pub fn nuit() -> bool {
        vrai(NUIT)
    }

    fn basculer(&self, quoi: Bascule) {
        let radio = |allumee: bool| if allumee { "off" } else { "on" };
        match quoi {
            Bascule::Wifi => {
                faire(Outil::Nmcli, &["radio", "wifi", radio(self.wifi.as_ref().is_some_and(|w| w.0))]);
            }
            Bascule::Bluetooth => {
                let voulu = if self.bluetooth == Some(true) { "false" } else { "true" };
                let [service, objet, type_] = RADIO;
                faire(
                    Outil::Busctl,
                    &["--system", "set-property", service, objet, type_, "Powered", "b", voulu],
                );
            }
            Bascule::Silence => poser(SILENCE, mot(!self.silence)),
            Bascule::Nuit => poser(NUIT, mot(!self.nuit)),
            Bascule::Calme => poser(CALME, mot(!self.calme)),
            Bascule::Energie => {
                let voulu = PROFILS[(self.energie.unwrap_or(0) + 1) % PROFILS.len()];
                let [service, objet, type_] = ENERGIE;
                faire(
                    Outil::Busctl,
                    &["--system", "set-property", service, objet, type_, "ActiveProfile", "s", voulu],
                );
            }
        }
    }
}

fn regler(quoi: Curseur, valeur: u8) {
    match quoi {
        Curseur::Son => {
            faire(Outil::Wpctl, &["set-volume", "@DEFAULT_AUDIO_SINK@", &format!("{valeur}%")]);
            faire(Outil::Wpctl, &["set-mute", "@DEFAULT_AUDIO_SINK@", if valeur == 0 { "1" } else { "0" }]);
        }
        Curseur::Lumiere => {
            if let Some((nom, _, max)) = ecran(Path::new("/sys/class/backlight")) {
                // Jamais tout à fait noir : on ne retrouverait plus le réglage (REG-004).
                let brut = (max * u32::from(valeur.max(5)) / 100).max(1).to_string();
                let but = ["org.freedesktop.login1", "/org/freedesktop/login1/session/auto"];
                let appel = ["org.freedesktop.login1.Session", "SetBrightness", "ssu", "backlight"];
                faire(Outil::Busctl, &[&["--system", "call"], &but[..], &appel[..], &[&nom, &brut]].concat());
            }
        }
    }
}

fn finir(quoi: Fin) {
    match quoi {
        Fin::Veille => faire(Outil::Systemctl, &["suspend"]),
        Fin::Verrou => faire(Outil::Verrouiller, &[]),
        Fin::Redemarrer => faire(Outil::Systemctl, &["reboot"]),
        Fin::Eteindre => faire(Outil::Systemctl, &["poweroff"]),
    }
}

/// Les unités qui portent cette application, dans la liste de systemd.
fn unites_de(liste: &str, application: &str) -> Vec<String> {
    let siennes = liste.lines().filter_map(|l| l.split_whitespace().next()).filter(|unite| {
        !unite.ends_with(".slice")
            && abib_machine::application_de(unite).is_some_and(|a| a.eq_ignore_ascii_case(application))
    });
    siennes.map(String::from).collect()
}

/// Sous manque de mémoire, `systemd-oomd` ne connaît pas la fenêtre de devant : la Barre la lui dit (SES-005).
/// Il ne suit ce souhait que sous condition, écrite dans l'ADR-050.
fn proteger(application: &str, protegees: &mut Vec<String>) {
    let genres = ["--user", "list-units", "--type=scope,service", "--state=active", "--plain", "--no-legend"];
    let Some(liste) = sortie(Outil::Systemctl, &genres) else { return };
    let voulues = unites_de(&liste, application);
    let regler = |unite: &String, souhait: &str| {
        let souhait = format!("ManagedOOMPreference={souhait}");
        faire(Outil::Systemctl, &["--user", "set-property", "--runtime", unite, &souhait]);
    };
    // La nouvelle d'abord : à aucun moment tout n'est sans protection.
    voulues.iter().filter(|u| !protegees.contains(u)).for_each(|u| regler(u, "avoid"));
    // Une unité finie a déjà perdu la sienne.
    let vit = |unite: &String| liste.lines().any(|l| l.split_whitespace().next() == Some(unite));
    protegees.iter().filter(|u| !voulues.contains(u) && vit(u)).for_each(|u| regler(u, "none"));
    *protegees = voulues;
}

/// Lance sans attendre la fin, puis ramasse le programme quand il s'arrête.
fn laisser(commande: &mut Command) {
    // Les polices réduites de la Barre ne sont que pour elle.
    match commande.env_remove("FONTCONFIG_FILE").spawn() {
        Ok(mut enfant) => drop(std::thread::spawn(move || enfant.wait())),
        Err(erreur) => eprintln!("ouverture refusée : {erreur}"),
    }
}

/// Le moteur choisi dans Firefox, pas le nôtre.
fn web(demande: &str) {
    if Path::new("/usr/bin/firefox").exists() {
        laisser(Outil::Firefox.commande().args(["--search", demande]));
    } else {
        laisser(Outil::Flatpak.commande().args(["run", "org.mozilla.firefox", "--search", demande]));
    }
}

/// Bloque son fil. Dort tant que le tiroir est fermé.
pub fn servir(ordres: &Receiver<Ordre>, mut dire: impl FnMut(Systeme)) {
    let mut suivre = false;
    let mut protegees = Vec::new();
    // Lu une fois d'avance : le tiroir a sa bonne taille dès la première ouverture.
    let mut dernier = Systeme::lire();
    dire(dernier.clone());
    loop {
        let premier = if suivre {
            match ordres.recv_timeout(Duration::from_millis(900)) {
                Ok(ordre) => Some(ordre),
                Err(RecvTimeoutError::Timeout) => None,
                Err(RecvTimeoutError::Disconnected) => return,
            }
        } else {
            let Ok(ordre) = ordres.recv() else { return };
            Some(ordre)
        };
        // Un curseur tiré vite envoie cent valeurs : seule la dernière compte.
        let mut curseurs = [None, None];
        let mut devant = None;
        let mut suivant = premier;
        while let Some(ordre) = suivant {
            match ordre {
                Ordre::Suivre(oui) => suivre = oui,
                Ordre::Regler(quoi, valeur) => curseurs[usize::from(quoi == Curseur::Son)] = Some(valeur),
                Ordre::Basculer(quoi) => dernier.basculer(quoi),
                Ordre::Finir(quoi) => finir(quoi),
                Ordre::Ouvrir(chemin) => ouvrir(&chemin),
                Ordre::Web(demande) => web(&demande),
                Ordre::Reglages(mots) => ouvrir_les_reglages(&mots),
                Ordre::FinirFilm => crate::prise::nettoyer(),
                Ordre::Devant(application) => devant = Some(application),
            }
            suivant = ordres.try_recv().ok();
        }
        for (quoi, valeur) in [Curseur::Lumiere, Curseur::Son].into_iter().zip(curseurs) {
            if let Some(valeur) = valeur {
                regler(quoi, valeur);
            }
        }
        if let Some(application) = devant {
            proteger(&application, &mut protegees);
        }
        if !suivre {
            continue;
        }
        let lu = Systeme::lire();
        if lu != dernier {
            dernier = lu.clone();
            dire(lu);
        }
    }
}

#[cfg(test)]
mod essais {
    use super::*;

    #[test]
    fn une_panne_de_lecture_n_est_pas_une_absence_de_micro() {
        let source = r#"[{"id":4,"info":{"props":{"media.class":"Audio/Source"}}}]"#;
        let juger = |lu: Option<&str>, objets: Option<&str>| juger_micro(lu, || objets.map(str::to_owned));
        assert_eq!(juger(Some("Volume: 0.80 [MUTED]"), None), Micro::Present { muet: true });
        assert_eq!(juger(Some("charabia"), Some("[]")), Micro::Inconnu);
        assert_eq!(juger(None, Some(source)), Micro::Inconnu);
        assert_eq!(juger(None, None), Micro::Inconnu);
        assert_eq!(juger(None, Some("")), Micro::Inconnu);
        assert_eq!(juger(None, Some("[]")), Micro::Absent);
    }

    #[test]
    fn les_unites_d_une_application_se_reconnaissent() {
        let liste = "app-flatpak-org.mozilla.firefox-4242.scope loaded active running Firefox\n\
                     app-cosmic-org.mozilla.firefox-12.scope loaded active running Firefox\n\
                     abib-barre.service loaded active running La Barre\n\
                     app-org.gnome.Loupe-7.scope loaded active running Loupe\n";
        let deux = ["app-flatpak-org.mozilla.firefox-4242.scope", "app-cosmic-org.mozilla.firefox-12.scope"];
        assert_eq!(unites_de(liste, "org.mozilla.Firefox"), deux);
        assert_eq!(unites_de(liste, "org.gnome.Loupe"), ["app-org.gnome.Loupe-7.scope"]);
        assert!(unites_de(liste, "abib-barre").is_empty());
    }

    #[test]
    fn les_reponses_du_systeme_se_lisent() {
        assert_eq!(volume("Volume: 0.45"), Some((45, false)));
        assert_eq!(volume("Volume: 1.30 [MUTED]"), Some((100, true)));
        assert_eq!(volume("Error"), None);
        assert_eq!(reseau("no:Voisin\nyes:UCAD\\: salle 2"), Some("UCAD: salle 2".into()));
        assert_eq!(reseau("no:Voisin"), None);
        assert_eq!(pour_cent(1, 3), 33);
        assert_eq!(pour_cent(96_000, 96_000), 100);
    }
}

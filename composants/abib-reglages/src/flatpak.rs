// SPDX-License-Identifier: GPL-3.0-or-later
//! Les applications installées : ce qu'elles peuvent faire, ce qu'une mise à jour demande en plus, leur retrait (APP, ISO).
use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};
use std::process::Command;

/// Un accès technique : `sockets=x11`, `filesystems=home`, `talk=org.exemple.Nom`.
pub(crate) type Acces = String;
pub(crate) type Permissions = BTreeSet<Acces>;

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(crate) struct Application {
    pub(crate) id: String,
    pub(crate) nom: String,
    pub(crate) version: String,
    pub(crate) taille: u64,
    /// Installée pour ce compte seul.
    pub(crate) a_soi: bool,
    /// Pourquoi l'éditeur l'a arrêtée (APP-006).
    pub(crate) finie: Option<String>,
    pub(crate) acces: Permissions,
    /// Retirés par la personne.
    pub(crate) retires: Permissions,
    /// Ce que la nouvelle version demande en plus et attend (APP-003).
    pub(crate) en_plus: Permissions,
    /// Cette version est déjà posée, et ABIB lui coupe ces accès en attendant.
    pub(crate) posee: bool,
    pub(crate) donnees: u64,
    /// Jours depuis la dernière ouverture (ISO-005).
    pub(crate) sans_ouvrir: u64,
}

/// Du plus grave au moins grave. Le début de l'accès, puis la clé de sa phrase (ISO-002, ISO-010).
const PHRASES: [(&str, &str); 23] = [
    ("talk=org.freedesktop.Flatpak", "acces-hors-bac"),
    ("sockets=session-bus", "acces-session"),
    ("sockets=system-bus", "acces-systeme"),
    ("filesystems=host", "acces-tout"),
    // Tous les bus à la fois, l'interdit de sortir du bac compris.
    ("talk=org.freedesktop.*", "acces-session"),
    ("talk=org.freedesktop.systemd1", "acces-hors-bac"),
    ("filesystems=home", "acces-dossiers"),
    ("devices=all", "acces-appareils"),
    ("devices=input", "acces-manettes"),
    ("sockets=x11", "acces-x11"),
    ("sockets=pulseaudio", "acces-micro"),
    ("talk=org.freedesktop.secrets", "acces-mots-de-passe"),
    ("filesystems=xdg-documents", "acces-documents"),
    ("filesystems=xdg-pictures", "acces-images"),
    ("filesystems=xdg-download", "acces-telechargements"),
    ("filesystems=xdg-music", "acces-musique"),
    ("filesystems=xdg-videos", "acces-videos"),
    ("filesystems=xdg-desktop", "acces-bureau"),
    ("filesystems=/run/media", "acces-cles"),
    ("filesystems=/media", "acces-cles"),
    ("shared=network", "acces-internet"),
    ("sockets=cups", "acces-imprimantes"),
    ("sockets=ssh-auth", "acces-ssh"),
];
/// Les premiers : ils sautent aux yeux dans la fiche.
const GRAVES: usize = 11;

/// Ce que presque toute application demande, et qui ne lui montre rien d'autre qu'elle-même. Le reste se dit.
const ANODINS: [&str; 10] = [
    "shared=ipc",
    "sockets=wayland",
    "sockets=fallback-x11",
    "devices=dri",
    "talk=org.freedesktop.portal",
    "talk=org.freedesktop.Notifications",
    "talk=org.kde.StatusNotifierWatcher",
    "talk=com.canonical.AppMenu.Registrar",
    "talk=org.freedesktop.ScreenSaver",
    "talk=org.a11y.Bus",
];

/// Le rang et la clé de la phrase. `None` : rien à dire à une personne (Wayland, carte graphique).
pub(crate) fn phrase(acces: &str) -> Option<(usize, &'static str)> {
    // Le même dossier sous un autre nom.
    let nu = acces.strip_suffix(":ro").or_else(|| acces.strip_suffix(":rw")).unwrap_or(acces);
    let partout = ["filesystems=~", "filesystems=/home", "filesystems=/var/home", "filesystems=/var"];
    let acces = if partout.contains(&nu.trim_end_matches('/')) { "filesystems=home" } else { acces };
    let convient = |debut: &str| {
        acces.strip_prefix(debut).is_some_and(|r| r.is_empty() || r.starts_with([':', '/', '.']))
    };
    if let Some((rang, (_, cle))) = PHRASES.iter().enumerate().find(|(_, (d, _))| convient(d)) {
        return Some((rang, cle));
    }
    // Un accès que l'on ne connaît pas se dit quand même : « elle ne voit rien » serait faux (ISO-002, C12).
    if acces.starts_with("filesystems=") {
        return Some((PHRASES.len(), "acces-autre-dossier"));
    }
    (!ANODINS.iter().any(|d| convient(d))).then_some((PHRASES.len() + 1, "acces-technique"))
}

pub(crate) fn grave(acces: &str) -> bool {
    phrase(acces).is_some_and(|(rang, _)| rang < GRAVES)
}

/// Les accès d'un fichier `metadata`. Un « ! » retire : il va dans la seconde liste.
pub(crate) fn permissions(texte: &str) -> (Permissions, Permissions) {
    let (mut donnes, mut retires) = (Permissions::new(), Permissions::new());
    let mut section = "";
    for ligne in texte.lines().map(str::trim) {
        if let Some(nom) = ligne.strip_prefix('[').and_then(|l| l.strip_suffix(']')) {
            section = nom;
            continue;
        }
        let Some((cle, valeur)) = ligne.split_once('=') else { continue };
        match section {
            "Context" => {
                for v in valeur.split(';').filter(|v| !v.is_empty()) {
                    match v.strip_prefix('!') {
                        Some(v) => retires.insert(format!("{cle}={v}")),
                        // `home:ro` et `home` ne sont pas le même accès : lire n'est pas modifier.
                        None => donnes.insert(format!("{cle}={v}")),
                    };
                }
            }
            "Session Bus Policy" => drop(match valeur {
                "talk" | "own" => donnes.insert(format!("talk={cle}")),
                "none" => retires.insert(format!("talk={cle}")),
                _ => false,
            }),
            "System Bus Policy" => drop(match valeur {
                "talk" | "own" => donnes.insert(format!("talk-systeme={cle}")),
                "none" => retires.insert(format!("talk-systeme={cle}")),
                _ => false,
            }),
            _ => {}
        }
    }
    (donnes, retires)
}

/// `home` couvre `xdg-documents` et `home:ro`. Une demande déjà couverte n'est pas un accès de plus.
fn couvert(acces: &str, avant: &Permissions) -> bool {
    if avant.contains(acces) {
        return true;
    }
    let nu = acces.strip_suffix(":ro").unwrap_or(acces);
    if nu != acces && (avant.contains(nu) || avant.contains(&format!("{nu}:rw"))) {
        return true;
    }
    let ecrit = nu == acces;
    let large = |quoi: &str| avant.contains(quoi) || (!ecrit && avant.contains(&format!("{quoi}:ro")));
    nu.strip_prefix("filesystems=").is_some_and(|dossier| {
        // `xdg-run` porte les prises des services, et `~/.var/app` les données des autres : ni `home` ni `host`
        // ne les donnent.
        let a_part = dossier.starts_with("xdg-run") || dossier.contains("..") || dossier.contains(".var");
        let chez_soi = dossier.starts_with("xdg-") || dossier.starts_with('~') || dossier == "home";
        let ailleurs = ["/home", "/media", "/opt", "/run/media", "/srv"]
            .iter()
            .any(|d| dossier.strip_prefix(d).is_some_and(|r| r.is_empty() || r.starts_with('/')));
        !a_part
            && ((chez_soi || ailleurs) && large("filesystems=host") || chez_soi && large("filesystems=home"))
    }) || nu == "sockets=fallback-x11" && avant.contains("sockets=x11")
        || nu.starts_with("devices=") && avant.contains("devices=all")
        || nu.starts_with("talk=") && avant.contains("sockets=session-bus")
}

/// Ce que la nouvelle version demande et que l'ancienne n'avait pas. Même un accès sans phrase bloque.
pub(crate) fn en_plus(avant: &Permissions, apres: &Permissions) -> Permissions {
    apres.iter().filter(|a| !couvert(a, avant)).cloned().collect()
}

/// La même question, interdictions comprises. Perdre un « pas mes documents » ouvre les documents, et un accès que
/// l'ancienne s'interdisait n'est pas couvert par un accès plus large (APP-003).
fn elargie(
    (donnes, retires): &(Permissions, Permissions),
    (demandes, interdits): &(Permissions, Permissions),
) -> Permissions {
    let nu = |a: &str| a.split(':').next().unwrap_or(a).to_owned();
    let nus = |p: &Permissions| p.iter().map(|a| nu(a)).collect::<BTreeSet<_>>();
    let (interdits_avant, interdits) = (nus(retires), nus(interdits));
    let mut plus = en_plus(donnes, demandes);
    plus.extend(demandes.iter().filter(|a| interdits_avant.contains(&nu(a))).cloned());
    let rouvert = |a: &&String| !interdits.contains(*a) && couvert(&format!("{a}:ro"), demandes);
    plus.extend(interdits_avant.iter().filter(rouvert).cloned());
    plus
}

/// L'option de `flatpak override` qui retire ou rend un accès.
pub(crate) fn option(acces: &str, rendre: bool) -> Option<String> {
    let (genre, valeur) = acces.split_once('=')?;
    let nom = match genre {
        "sockets" => "socket",
        "devices" => "device",
        "shared" => "share",
        "filesystems" => "filesystem",
        "talk-systeme" => {
            return Some(format!("--system-{}talk-name={valeur}", if rendre { "" } else { "no-" }));
        }
        "talk" => return Some(format!("--{}talk-name={valeur}", if rendre { "" } else { "no-" })),
        _ => return None,
    };
    let valeur = if rendre { valeur } else { valeur.split(':').next().unwrap_or(valeur) };
    Some(match (nom, rendre) {
        ("share", false) => format!("--unshare={valeur}"),
        (_, true) => format!("--{nom}={valeur}"),
        (_, false) => format!("--no{nom}={valeur}"),
    })
}

/// « 1,5 Mo », « 340.2 MB » : flatpak n'écrit pas d'octets.
fn octets(texte: &str) -> u64 {
    let nombre: String = texte.chars().take_while(|c| c.is_ascii_digit() || *c == '.' || *c == ',').collect();
    let unite = texte.trim_start_matches(|c: char| !c.is_alphabetic());
    let facteur = match unite.chars().next().unwrap_or('b').to_ascii_lowercase() {
        'k' => 1e3,
        'm' => 1e6,
        'g' => 1e9,
        't' => 1e12,
        _ => 1.0,
    };
    let valeur = nombre.replace(',', ".").parse::<f64>().unwrap_or(0.0) * facteur;
    #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss, reason = "un poids positif et borné")]
    let entier = valeur.clamp(0.0, 1e15) as u64;
    entier
}

fn liste(texte: &str) -> Vec<Application> {
    let une = |ligne: &str| {
        let mut champs = ligne.split('\t').map(str::trim);
        let id = champs.next().filter(|i| !i.is_empty())?.to_owned();
        let nom = champs.next().filter(|n| !n.is_empty()).unwrap_or(&id).to_owned();
        let version = champs.next()?.to_owned();
        let taille = octets(champs.next()?);
        let a_soi = champs.next()? == "user";
        // La raison peut contenir une virgule : tout ce qui suit « eol= » en fait partie.
        let finie = champs.next().and_then(|o| o.split_once("eol=")).map(|(_, r)| r.to_owned());
        Some(Application { id, nom, version, taille, a_soi, finie, ..Application::default() })
    };
    texte.lines().filter_map(une).collect()
}

fn flatpak(arguments: &[&str]) -> Result<String, String> {
    let garder = ["HOME", "XDG_RUNTIME_DIR", "DBUS_SESSION_BUS_ADDRESS", "XDG_DATA_HOME"];
    let env = garder.iter().filter_map(|n| Some((*n, std::env::var_os(n)?)));
    let issue = Command::new("/usr/bin/flatpak")
        .args(arguments)
        .env_clear()
        .envs(env)
        .env("LC_ALL", "C.UTF-8")
        .env("PATH", "/usr/bin")
        .stdin(std::process::Stdio::null())
        .output()
        .map_err(|e| e.to_string())?;
    if issue.status.success() {
        Ok(String::from_utf8_lossy(&issue.stdout).into_owned())
    } else {
        Err(String::from_utf8_lossy(&issue.stderr).trim().to_owned())
    }
}

const fn ou(a_soi: bool) -> &'static str {
    if a_soi { "--user" } else { "--system" }
}

fn donnees(id: &str) -> PathBuf {
    PathBuf::from(std::env::var_os("HOME").unwrap_or_default()).join(".var/app").join(id)
}

/// Sans suivre de lien : un lien vers le disque entier ne compte pas.
pub(crate) fn poids(dossier: &Path) -> u64 {
    let entrees = std::fs::read_dir(dossier).into_iter().flatten().flatten();
    let un = |e: std::fs::DirEntry| match e.metadata() {
        Ok(m) if m.is_dir() => poids(&e.path()),
        Ok(m) => m.len(),
        Err(_) => 0,
    };
    entrees.map(un).fold(0, u64::saturating_add)
}

/// Les accès que la personne n'a pas encore acceptés, par application.
type Attente = BTreeMap<String, Permissions>;

fn attente() -> PathBuf {
    abib_machine::configuration().join("abib/applications-en-attente.json")
}

fn en_attente() -> Attente {
    abib_etat::lire::<Attente>(&attente()).ok().flatten().unwrap_or_default()
}

fn garder(attentes: &Attente) -> Result<(), String> {
    let texte = serde_json::to_vec_pretty(attentes).map_err(|e| e.to_string())?;
    abib_etat::ecrire(&attente(), &texte).map_err(|e| e.to_string())
}

pub(crate) fn presente(id: &str) -> bool {
    flatpak(&["info", "--show-ref", id]).is_ok()
}

pub(crate) fn lire() -> Result<Vec<Application>, String> {
    let texte = flatpak(&[
        "list",
        "--app",
        "--columns=application:f,name:f,version:f,size:f,installation:f,options:f",
    ])?;
    let mut applications = liste(&texte);
    let mut attentes = en_attente();
    for a in &mut applications {
        let demandes =
            permissions(&flatpak(&["info", "--show-metadata", ou(a.a_soi), &a.id]).unwrap_or_default()).0;
        let regles = |ou| permissions(&flatpak(&["override", ou, "--show", &a.id]).unwrap_or_default());
        (a.acces, a.retires) = en_vigueur(demandes, regles("--system"), regles("--user"));
        a.sans_ouvrir = abib_machine::vues::jours_sans_ouvrir(&a.id);
        a.en_plus = attentes.remove(&a.id).unwrap_or_default();
        a.posee = !a.a_soi && coupes_en_attente(&a.id, &a.en_plus).is_ok_and(|c| !c.is_empty());
        a.donnees = poids(&donnees(&a.id));
    }
    applications.sort_by_key(|a| a.nom.to_lowercase());
    Ok(applications)
}

/// Ce que l'application demande, corrigé par ABIB (ISO-003), puis par la personne, qui a le dernier mot.
fn en_vigueur(
    demandes: Permissions,
    (mut donnes, mut retires): (Permissions, Permissions),
    (rendus, coupes): (Permissions, Permissions),
) -> (Permissions, Permissions) {
    let nu = |a: &str| a.split(':').next().unwrap_or(a).to_owned();
    let rendus_nus: BTreeSet<String> = rendus.iter().map(|a| nu(a)).collect();
    retires.retain(|a| !rendus_nus.contains(&nu(a)));
    retires.extend(coupes);
    donnes.extend(demandes);
    (donnes, retires)
}

/// `flatpak override` écrit `!home`. La base écrit `home` ou `home:ro` : les deux sont retirés par le même mot.
pub(crate) fn retire(application: &Application, acces: &str) -> bool {
    let nu = acces.split(':').next().unwrap_or(acces);
    application.retires.iter().any(|r| r.split(':').next() == Some(nu))
}

pub(crate) fn permettre(id: &str, acces: &str, rendre: bool) -> Result<(), String> {
    let option = option(acces, rendre).ok_or("accès inconnu")?;
    flatpak(&["override", "--user", &option, id]).map(drop)
}

/// Ce que la personne a répondu aux questions du portail : accordé ou refusé, tout est redemandé (ISO-004).
pub(crate) fn oublier_les_reponses(id: &str) -> Result<(), String> {
    flatpak(&["permission-reset", id]).map(drop)
}

/// Garde ses données, ou les efface avec elle (APP-004).
pub(crate) fn retirer(application: &Application, effacer: bool) -> Result<(), String> {
    let mut arguments = vec!["uninstall", "--noninteractive", "-y", "--app", ou(application.a_soi)];
    if effacer {
        arguments.push("--delete-data");
    }
    arguments.push(&application.id);
    flatpak(&arguments).map(drop)
}

/// La version du dépôt demande autre chose que ce que la personne a lu.
pub(crate) const DEMANDE_CHANGEE: &str = "la demande a changé depuis";

/// Ce qu'une version du dépôt demande de plus que celle qui est installée, et laquelle.
fn demande_de_plus(
    a_soi: bool,
    id: &str,
    depot: &str,
    branche: &str,
) -> Result<(Permissions, String), String> {
    let (ou, quoi) = (ou(a_soi), format!("{id}//{branche}"));
    let ancien = flatpak(&["info", "--show-metadata", ou, id])?;
    let version = flatpak(&["remote-info", "--show-commit", ou, depot, &quoi])?.trim().to_owned();
    if version.len() != 64 || !version.bytes().all(|c| c.is_ascii_hexdigit()) {
        return Err("version sans empreinte".into());
    }
    let precise = format!("--commit={version}");
    let nouveau = flatpak(&["remote-info", "--show-metadata", &precise, ou, depot, &quoi])?;
    Ok((elargie(&permissions(&ancien), &permissions(&nouveau)), version))
}

/// Parmi les accès qui attendent un oui, ceux que la version posée demande et qui sont coupés chez la personne.
fn coupes_parmi(
    attendus: &Permissions,
    (demandes, interdits): &(Permissions, Permissions),
    coupes: &Permissions,
) -> Permissions {
    let nu = |a: &str| a.split(':').next().unwrap_or(a).to_owned();
    let dans = |liste: &Permissions, a: &String| liste.iter().any(|r| nu(r) == nu(a));
    let du = |a: &&String| {
        dans(coupes, a)
            && !dans(interdits, a)
            && (couvert(a, demandes) || couvert(&format!("{a}:ro"), demandes))
    };
    attendus.iter().filter(du).cloned().collect()
}

fn coupes_en_attente(id: &str, attendus: &Permissions) -> Result<Permissions, String> {
    if attendus.is_empty() {
        return Ok(Permissions::new());
    }
    let posee = permissions(&flatpak(&["info", "--show-metadata", "--system", id])?);
    let coupes = permissions(&flatpak(&["override", "--user", "--show", id])?).1;
    Ok(coupes_parmi(attendus, &posee, &coupes))
}

/// Pose la version examinée, et elle seule. Une application de tous ne laisse pas choisir sa version sans être
/// administrateur : on relit alors ce qui est venu. S'il demande plus, c'est coupé tout de suite, et cela attend un oui.
fn poser_l_examinee(a_soi: bool, id: &str, version: &str) -> Result<Permissions, String> {
    let ou = ou(a_soi);
    if a_soi {
        let precise = format!("--commit={version}");
        flatpak(&["update", "--noninteractive", "-y", "--app", ou, &precise, id])?;
        return Ok(Permissions::new());
    }
    let avant = permissions(&flatpak(&["info", "--show-metadata", ou, id])?);
    flatpak(&["update", "--noninteractive", "-y", "--app", ou, id])?;
    if flatpak(&["info", "--show-commit", ou, id]).is_ok_and(|venue| venue.trim() == version) {
        return Ok(Permissions::new());
    }
    let plus = match flatpak(&["info", "--show-metadata", ou, id]) {
        Ok(texte) => elargie(&avant, &permissions(&texte)),
        // Ce qui est venu ne se lit pas : rien de grave qu'elle n'avait pas ne s'ouvre en attendant.
        Err(e) => {
            eprintln!("{id} : version posée illisible, {e}");
            let graves = PHRASES.iter().take(GRAVES).map(|(acces, _)| (*acces).to_owned());
            graves.filter(|a| !couvert(a, &avant.0)).collect()
        }
    };
    for acces in &plus {
        if let Err(e) = permettre(id, acces, false) {
            eprintln!("{id} : {acces} reste ouvert, {e}");
        }
    }
    Ok(plus)
}

/// La personne accepte ce qu'elle a lu : la nouvelle version vient. Si elle demande plus qu'avant, elle attend encore.
pub(crate) fn accepter(application: &Application) -> Result<(), String> {
    let colonnes =
        flatpak(&["list", "--app", ou(application.a_soi), "--columns=application:f,origin:f,branch:f"])?;
    let place = colonnes.lines().find_map(|l| {
        let mut champs = l.split('\t').map(str::trim);
        (champs.next()? == application.id).then_some((champs.next()?, champs.next()?))
    });
    let (depot, branche) = place.ok_or("application partie")?;
    let (demande, version) = demande_de_plus(application.a_soi, &application.id, depot, branche)?;
    if !demande.is_subset(&application.en_plus) {
        let mut attentes = en_attente();
        attentes.insert(application.id.clone(), demande);
        garder(&attentes)?;
        return Err(DEMANDE_CHANGEE.into());
    }
    // Déjà posée, et coupée par ABIB en attendant : le oui rend ce qui a été lu.
    if !application.a_soi {
        for acces in coupes_en_attente(&application.id, &application.en_plus)? {
            permettre(&application.id, &acces, true)?;
        }
    }
    let plus = poser_l_examinee(application.a_soi, &application.id, &version)?;
    let mut attentes = en_attente();
    attentes.remove(&application.id);
    if !plus.is_empty() {
        attentes.insert(application.id.clone(), plus);
    }
    garder(&attentes)
}

/// Met à jour ce qui ne demande rien de plus, et dit ce qui attend (APP-003).
pub(crate) fn mettre_a_jour() -> Result<Vec<String>, String> {
    let (avant, mut attentes) = (en_attente(), Attente::new());
    for a_soi in [true, false] {
        let lue = flatpak(&[
            "remote-ls",
            "--app",
            "--updates",
            ou(a_soi),
            "--columns=application:f,origin:f,branch:f",
        ]);
        // Hors ligne, on ne sait rien de neuf : ce qui attendait attend encore.
        let Ok(texte) = lue else {
            attentes.extend(avant.clone());
            continue;
        };
        for ligne in texte.lines() {
            let mut champs = ligne.split('\t').map(str::trim);
            let (Some(id), Some(depot), Some(branche)) = (champs.next(), champs.next(), champs.next()) else {
                continue;
            };
            // Une fiche illisible ne vaut pas accord : l'ancienne version reste, et sa demande aussi.
            let Ok((plus, version)) = demande_de_plus(a_soi, id, depot, branche) else {
                eprintln!("{id} : accès illisibles, mise à jour remise");
                attentes.extend(avant.get_key_value(id).map(|(i, p)| (i.clone(), p.clone())));
                continue;
            };
            if plus.is_empty() {
                match poser_l_examinee(a_soi, id, &version) {
                    Ok(venue) if venue.is_empty() => {}
                    Ok(venue) => drop(attentes.insert(id.to_owned(), venue)),
                    Err(e) => eprintln!("{id} : {e}"),
                }
            } else {
                attentes.insert(id.to_owned(), plus);
            }
        }
        // Les socles partagés n'ont pas d'accès à eux.
        if let Err(e) = flatpak(&["update", "--noninteractive", "-y", "--runtime", ou(a_soi)]) {
            eprintln!("socles : {e}");
        }
    }
    // Une version déjà posée n'est plus une mise à jour. Tant que la personne n'a pas répondu, la question reste.
    for (id, attendus) in &avant {
        match coupes_en_attente(id, attendus) {
            Ok(coupes) if coupes.is_empty() => {}
            Ok(coupes) => attentes.entry(id.clone()).or_default().extend(coupes),
            // Celle d'un seul compte n'est pas là : elle n'attend que par sa mise à jour.
            Err(_) => {}
        }
    }
    let nouvelles =
        attentes.iter().filter(|(id, p)| avant.get(*id) != Some(p)).map(|(id, _)| id.clone()).collect();
    garder(&attentes)?;
    Ok(nouvelles)
}

/// Une application ouverte : identifiant, unités, mémoire.
pub(crate) type Ouverte = (String, Vec<String>, u64);

pub(crate) fn ouvertes() -> Vec<Ouverte> {
    abib_machine::vues::app_slice().map(|racine| ouvertes_dans(&racine)).unwrap_or_default()
}

/// Microsecondes de calcul : la machine entière, puis chaque unité avec son application (ENE-008).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(crate) struct Calcul {
    pub(crate) machine: u64,
    pub(crate) unites: BTreeMap<String, (String, u64)>,
}

pub(crate) fn calcul() -> Calcul {
    let racine = Path::new("/sys/fs/cgroup");
    abib_machine::vues::app_slice().map(|apps| calcul_dans(racine, &apps)).unwrap_or_default()
}

fn calcul_dans(machine: &Path, apps: &Path) -> Calcul {
    let temps = |dossier: &Path| {
        let texte = std::fs::read_to_string(dossier.join("cpu.stat")).ok()?;
        texte.lines().find_map(|l| l.strip_prefix("usage_usec "))?.trim().parse::<u64>().ok()
    };
    let une = |entree: std::fs::DirEntry| {
        let unite = entree.file_name().to_string_lossy().into_owned();
        let id = abib_machine::application_de(&unite)?;
        Some((unite, (id, temps(&entree.path())?)))
    };
    let unites = std::fs::read_dir(apps).into_iter().flatten().flatten().filter_map(une).collect();
    Calcul { machine: temps(machine).unwrap_or(0), unites }
}

fn ouvertes_dans(racine: &Path) -> Vec<Ouverte> {
    let mut trouvees: BTreeMap<String, (Vec<String>, u64)> = BTreeMap::new();
    for entree in std::fs::read_dir(racine).into_iter().flatten().flatten() {
        let unite = entree.file_name().to_string_lossy().into_owned();
        let Some(id) = abib_machine::application_de(&unite) else { continue };
        let memoire = std::fs::read_to_string(entree.path().join("memory.current")).unwrap_or_default();
        let memoire = memoire.trim().parse::<u64>().unwrap_or(0);
        if memoire > 0 {
            let place = trouvees.entry(id).or_default();
            place.0.push(unite);
            place.1 = place.1.saturating_add(memoire);
        }
    }
    let mut ouvertes: Vec<Ouverte> = trouvees.into_iter().map(|(id, (u, m))| (id, u, m)).collect();
    ouvertes.sort_by(|a, b| b.2.cmp(&a.2).then_with(|| a.0.cmp(&b.0)));
    ouvertes
}

/// Demande la fin, puis l'impose si rien ne vient : c'est la règle d'arrêt de systemd.
pub(crate) fn fermer(unites: &[String]) -> Result<(), String> {
    let etat =
        Command::new("/usr/bin/systemctl").args(["--user", "stop", "--no-block", "--"]).args(unites).status();
    etat.map_err(|e| e.to_string()).and_then(|e| if e.success() { Ok(()) } else { Err(e.to_string()) })
}

#[cfg(test)]
mod essais {
    use super::*;

    fn p(liste: &[&str]) -> Permissions {
        liste.iter().map(|s| (*s).to_owned()).collect()
    }

    #[test]
    fn la_fiche_se_lit() {
        let texte = "[Application]\nname=a.b.C\n[Context]\nshared=network;ipc;\nfilesystems=home:ro;!host;\n\
                     [Session Bus Policy]\norg.freedesktop.secrets=talk\norg.x=none\n";
        let (donnes, retires) = permissions(texte);
        assert_eq!(
            donnes,
            p(&["shared=network", "shared=ipc", "filesystems=home:ro", "talk=org.freedesktop.secrets"])
        );
        assert_eq!(retires, p(&["filesystems=host", "talk=org.x"]));
    }

    /// Chaque réduction livrée vise une application d'origine, et retire bien un accès grave.
    #[test]
    fn iso_003_les_reductions_livrees_retirent_ce_qu_elles_annoncent() {
        let racine = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../image/racine/usr/share/abib");
        let origine = std::fs::read_to_string(racine.join("applications-origine")).unwrap();
        let mut vues = 0;
        for fiche in std::fs::read_dir(racine.join("acces")).unwrap().flatten() {
            let id = fiche.file_name().to_string_lossy().into_owned();
            assert!(origine.lines().any(|l| l == id), "{id} n'est pas installée d'origine");
            let (donnes, retires) = permissions(&std::fs::read_to_string(fiche.path()).unwrap());
            assert!(!retires.is_empty() && retires.iter().all(|a| grave(a)), "{id} : {retires:?}");
            assert!(!donnes.iter().any(|a| grave(a)), "{id} rend un accès grave : {donnes:?}");
            vues += 1;
        }
        assert!(vues >= 4);
    }

    #[test]
    fn iso_003_la_personne_a_le_dernier_mot_sur_nos_reductions() {
        let abib = || (p(&["filesystems=xdg-documents"]), p(&["filesystems=host"]));
        let demandes = || p(&["filesystems=host", "sockets=x11"]);
        let (acces, retires) = en_vigueur(demandes(), abib(), (p(&[]), p(&["sockets=x11"])));
        assert_eq!(acces, p(&["filesystems=host", "filesystems=xdg-documents", "sockets=x11"]));
        assert_eq!(retires, p(&["filesystems=host", "sockets=x11"]));
        let (_, retires) = en_vigueur(demandes(), abib(), (p(&["filesystems=host:ro"]), p(&[])));
        assert_eq!(retires, p(&[]), "rendu par la personne");
    }

    #[test]
    fn app_003_une_interdiction_perdue_est_un_acces_de_plus() {
        let lire = |t: &str| permissions(&format!("[Context]\nfilesystems={t}\n"));
        let plus =
            |avant: &str, apres: &str| elargie(&lire(avant), &lire(apres)).into_iter().collect::<Vec<_>>();
        assert_eq!(plus("home;!xdg-documents;", "home;"), ["filesystems=xdg-documents"]);
        assert_eq!(
            plus("home;!xdg-documents;", "home;xdg-documents:ro;"),
            ["filesystems=xdg-documents", "filesystems=xdg-documents:ro"]
        );
        assert_eq!(plus("home;!xdg-documents;", "home;!xdg-documents;").len(), 0);
        assert_eq!(plus("home;!xdg-documents;", "!xdg-documents;").len(), 0);
        assert_eq!(plus("home;!xdg-documents;", "xdg-music;").len(), 0, "plus étroit");
        assert_eq!(plus("home;", "home;!xdg-documents;").len(), 0);
    }

    #[test]
    fn app_003_ce_qu_abib_a_coupe_en_attendant_se_retrouve() {
        let posee = permissions("[Context]\nfilesystems=home;!xdg-music;\nshared=network;\n");
        let coupes = p(&["filesystems=home", "filesystems=xdg-music", "filesystems=xdg-documents"]);
        let attendus = p(&[
            "filesystems=home",
            "filesystems=xdg-documents",
            "filesystems=xdg-music",
            "shared=network",
            "sockets=x11",
        ]);
        // Rien de ce que la personne n'a pas lu, ni de ce qui n'est pas coupé.
        assert_eq!(
            coupes_parmi(&attendus, &posee, &coupes),
            p(&["filesystems=home", "filesystems=xdg-documents"])
        );
        assert_eq!(coupes_parmi(&p(&[]), &posee, &coupes).len(), 0);
        // La nouvelle version n'est pas encore là : ses accès ne sont pas à rendre.
        let ancienne = permissions("[Context]\nshared=network;\n");
        assert_eq!(coupes_parmi(&attendus, &ancienne, &coupes).len(), 0);
        assert_eq!(option("talk-systeme=org.a", false).as_deref(), Some("--system-no-talk-name=org.a"));
    }

    #[test]
    fn un_acces_de_plus_attend_un_acces_couvert_passe() {
        let avant = p(&["filesystems=home:ro", "shared=ipc", "sockets=x11"]);
        assert_eq!(en_plus(&avant, &p(&["shared=network"])), p(&["shared=network"]));
        assert!(en_plus(&avant, &p(&["filesystems=xdg-documents:ro", "sockets=fallback-x11"])).is_empty());
        // Lire n'est pas modifier.
        assert_eq!(en_plus(&avant, &p(&["filesystems=home"])).len(), 1);
        assert_eq!(en_plus(&avant, &p(&["filesystems=xdg-documents"])).len(), 1);
        assert_eq!(en_plus(&p(&["filesystems=host"]), &p(&["filesystems=home"])).len(), 0);
        // Une prise de service ouvre une porte que `home` et `host` n'ouvrent pas.
        for (large, porte) in [
            ("home", "xdg-run/podman"),
            ("home", "xdg-run/gnupg:ro"),
            ("host", "xdg-run/docker"),
            ("host", "/run/docker.sock"),
            ("host", "/var/run/docker.sock"),
            ("host", "host-etc"),
            ("home", "~/.var/app/org.x.Y"),
        ] {
            let (avant, apres) =
                (p(&[&format!("filesystems={large}")]), p(&[&format!("filesystems={porte}")]));
            assert_eq!(en_plus(&avant, &apres), apres, "{large} ne donne pas {porte}");
        }
        assert!(en_plus(&p(&["filesystems=host"]), &p(&["filesystems=/run/media:ro"])).is_empty());
        // Un accès dont on n'a pas la phrase bloque quand même.
        assert_eq!(en_plus(&avant, &p(&["features=devel"])).len(), 1);
    }

    #[test]
    fn retirer_puis_rendre_parle_la_langue_de_flatpak() {
        for (acces, sans, avec) in [
            ("shared=network", "--unshare=network", "--share=network"),
            ("filesystems=home:ro", "--nofilesystem=home", "--filesystem=home:ro"),
            ("sockets=pulseaudio", "--nosocket=pulseaudio", "--socket=pulseaudio"),
            ("talk=a.b", "--no-talk-name=a.b", "--talk-name=a.b"),
        ] {
            assert_eq!(option(acces, false).as_deref(), Some(sans));
            assert_eq!(option(acces, true).as_deref(), Some(avec));
        }
    }

    #[test]
    fn la_liste_de_flatpak_se_lit() {
        let texte = "org.a.B\tCarnet\t1.2\t1.5\u{a0}MB\tuser\tuser,current\norg.c.D\t\t\t340 kB\tsystem\tsystem,current,eol=finie, vraiment\n";
        let l = liste(texte);
        assert_eq!((l[0].nom.as_str(), l[0].taille, l[0].a_soi), ("Carnet", 1_500_000, true));
        assert_eq!((l[1].nom.as_str(), l[1].finie.as_deref()), ("org.c.D", Some("finie, vraiment")));
    }

    #[test]
    fn ene_008_le_temps_de_calcul_se_lit_par_unite() {
        let racine = std::env::temp_dir().join(format!("abib-calcul-{}", std::process::id()));
        for (unite, temps) in
            [("app-org.a.B-12.scope", "40"), ("dbus.service", "9"), ("app-org.a.B-13.scope", "2")]
        {
            std::fs::create_dir_all(racine.join(unite)).unwrap();
            std::fs::write(racine.join(unite).join("cpu.stat"), format!("usage_usec {temps}\nuser_usec 1\n"))
                .unwrap();
        }
        std::fs::write(racine.join("cpu.stat"), "usage_usec 100\n").unwrap();
        let lu = calcul_dans(&racine, &racine);
        std::fs::remove_dir_all(&racine).unwrap();
        assert_eq!(lu.machine, 100);
        assert_eq!(lu.unites.get("app-org.a.B-12.scope"), Some(&("org.a.B".to_owned(), 40)));
        assert_eq!(lu.unites.len(), 2, "un service n'est pas une application : {:?}", lu.unites);
    }

    #[test]
    fn les_phrases_vont_du_plus_grave_au_moins_grave() {
        assert!(phrase("filesystems=host") < phrase("shared=network"));
        for rien in ["sockets=wayland", "devices=dri", "talk=org.freedesktop.portal.Desktop"] {
            assert!(phrase(rien).is_none(), "{rien}");
        }
        // Un accès puissant et mal connu ne se tait jamais.
        for (acces, cle) in [
            ("filesystems=xdg-config", "acces-autre-dossier"),
            ("filesystems=xdg-run/gnupg", "acces-autre-dossier"),
            ("sockets=gpg-agent", "acces-technique"),
            ("talk-systeme=org.freedesktop.login1", "acces-technique"),
        ] {
            assert_eq!(phrase(acces).map(|p| p.1), Some(cle), "{acces}");
        }
        assert!(
            ["filesystems=/var/home", "talk=org.freedesktop.systemd1", "talk=org.freedesktop.*"]
                .iter()
                .all(|a| grave(a))
        );
        assert_eq!(phrase("filesystems=xdg-download/x").map(|p| p.1), Some("acces-telechargements"));
        assert_eq!(phrase("filesystems=~/Jeux").map(|p| p.1), Some("acces-autre-dossier"));
        assert!(grave("sockets=pulseaudio") && !grave("shared=network"));
    }
}

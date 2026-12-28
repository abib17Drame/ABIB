// SPDX-License-Identifier: GPL-3.0-or-later
//! Images, films et partages de l'écran (AUD-007 à AUD-010, ADR-051).
//!
//! Le portail de COSMIC lit l'écran, GStreamer écrit le fichier. La Barre choisit, se cache et range.
use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::process::Stdio;
use std::time::Duration;

use cosmic::app::Task;
use cosmic::cctk::wayland_client::protocol::wl_output::Transform;
use cosmic::iced::event::wayland::OutputEvent;
use cosmic::iced::platform_specific::runtime::wayland::layer_surface::{
    IcedOutput, SctkLayerSurfaceSettings,
};
use cosmic::iced::platform_specific::shell::commands::layer_surface::{
    Anchor, KeyboardInteractivity, Layer, destroy_layer_surface, get_layer_surface,
};
use cosmic::iced::{Limits, window};
use zbus::Connection;
use zbus::{ObjectPath, OwnedVariant, Variant};

use crate::affichage::{Bureau, Message};
use crate::feuille::Annonce;
use crate::menu::Geste;
use crate::services::textes;
use crate::systeme::{Ordre, Outil};
use crate::zoneur::{Fin, GesteZone, Zoneur};

const PORTAIL: &str = "org.freedesktop.impl.portal.desktop.cosmic";
const OBJET: &str = "/org/freedesktop/portal/desktop";
const SESSIONS: &str = "/org/freedesktop/portal/desktop/session";
/// La nôtre : toujours la même, pour retrouver un film que la Barre aurait laissé en tombant.
const LA_NOTRE: &str = "/org/freedesktop/portal/desktop/session/abib/prise";
const FILM: &str = "abib-film.service";
/// L'annonce « image rangée ». La toucher ouvre le fichier.
pub const RANGEE: u32 = u32::MAX - 1;
/// Deux images à 30 Hz, et de quoi laisser les Réglages masquer un code.
/// Ce que le portail met à retirer un flux, quand il le retire.
const PARTI: Duration = Duration::from_millis(100);
const CACHEE: Duration = Duration::from_millis(250);
const NOMMEES: usize = 4;

/// Un écran, vu par la connexion qui dessine la Barre.
#[derive(Clone, Debug)]
pub struct Ecran {
    sortie: cosmic::cctk::wayland_client::protocol::wl_output::WlOutput,
    nom: String,
    taille: (f64, f64),
    /// Vrais pixels par pixel d'écran.
    facteur: f64,
    /// Ce qui redresse l'image d'un écran tourné, dans les mots de GStreamer.
    redresse: Option<&'static str>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Cible {
    Ecran(usize),
    Fenetre(usize),
    Zone(usize),
}

/// Ce que le portail doit lire : le nom d'un écran, ou l'identifiant d'une fenêtre.
#[derive(Clone, Debug)]
struct Source {
    ecran: Option<String>,
    fenetre: Option<String>,
    zone: Option<Zoneur>,
    redresse: Option<&'static str>,
}

#[derive(Default)]
pub struct Prise {
    ecrans: Vec<Ecran>,
    /// Les écrans que le menu ouvert nomme.
    nommes: Vec<String>,
    /// La zone en cours de choix, sa surface, son écran, et si c'est pour un film.
    zone: Option<(Zoneur, window::Id, Ecran, bool)>,
    /// La Barre cachée par un film, revenue parce que la souris l'a cherchée au bord.
    revenue: bool,
    /// La dernière image ou le dernier film rangé.
    derniere: Option<PathBuf>,
}

type Issue<T> = Result<T, String>;

fn dit(erreur: impl std::fmt::Display) -> String {
    erreur.to_string()
}

/// Appelle le portail. Sa réponse porte un code : zéro, c'est fait.
async fn portail<C: serde::Serialize + zbus::Type>(
    bus: &Connection,
    methode: &str,
    corps: &C,
) -> Issue<HashMap<String, OwnedVariant>> {
    let interface = Some("org.freedesktop.impl.portal.ScreenCast");
    let appel = bus.call_method(Some(PORTAIL), OBJET, interface, methode, corps);
    let reponse = tokio::time::timeout(Duration::from_secs(10), appel).await.map_err(dit)?.map_err(dit)?;
    let (code, suite): (u32, HashMap<String, OwnedVariant>) = reponse.body().deserialize().map_err(dit)?;
    (code == 0).then_some(suite).ok_or_else(|| format!("{methode} : code {code}"))
}

/// Ferme un partage. Le portail prévient l'application, qui voit son image finir.
pub async fn fermer(bus: &Connection, session: &str) -> zbus::Result<()> {
    let interface = Some("org.freedesktop.impl.portal.Session");
    bus.call_method(Some(PORTAIL), session, interface, "Close", &()).await.map(drop)
}

/// Le choix déjà fait, tel que le portail de COSMIC l'écrit lui-même : `(suv)`, puis `(asas)` dedans.
fn choix(ecrans: Vec<&str>, fenetres: Vec<&str>) -> Variant<'static> {
    let (ecrans, fenetres): (Vec<String>, Vec<String>) =
        (ecrans.into_iter().map(String::from).collect(), fenetres.into_iter().map(String::from).collect());
    Variant::from(("COSMIC", 1_u32, Variant::from((ecrans, fenetres))))
}

/// Le nœud PipeWire de la source, et sa taille en pixels. Aucun dialogue : le geste est déjà fait.
async fn ouvrir(bus: &Connection, source: &Source, film: bool) -> Issue<(u32, (i32, i32))> {
    #[expect(clippy::let_underscore_must_use, reason = "aucune prise ouverte : c'est l'état voulu")]
    let _ = fermer(bus, LA_NOTRE).await;
    let session = ObjectPath::try_from(LA_NOTRE).map_err(dit)?;
    let demande = ObjectPath::try_from("/org/freedesktop/portal/desktop/request/abib/prise").map_err(dit)?;
    let vide = HashMap::<&str, Variant<'_>>::new();
    portail(bus, "CreateSession", &(&demande, &session, "", &vide)).await?;
    let ecrans: Vec<&str> = source.ecran.as_deref().into_iter().collect();
    let fenetres: Vec<&str> = source.fenetre.as_deref().into_iter().collect();
    let choix = choix(ecrans, fenetres);
    let options = HashMap::from([
        ("types", Variant::from(3_u32)),
        // La souris gêne une image. Un film la suit.
        ("cursor_mode", Variant::from(if film { 2_u32 } else { 1 })),
        ("restore_data", choix),
    ]);
    portail(bus, "SelectSources", &(&demande, &session, "", &options)).await?;
    let mut rendu = portail(bus, "Start", &(&demande, &session, "", "", &vide)).await?;
    let flux = rendu.remove("streams").ok_or("aucune image")?;
    let flux: Vec<(u32, HashMap<String, OwnedVariant>)> = flux.try_into().map_err(dit)?;
    let (noeud, details) = flux.into_iter().next().ok_or("aucune image")?;
    let taille = details.get("size").and_then(|t| t.try_clone().ok()).ok_or("taille inconnue")?;
    Ok((noeud, taille.try_into().map_err(dit)?))
}

/// La chaîne de GStreamer. Rien n'y vient de la personne, sauf le chemin du fichier.
fn chaine(source: &Source, noeud: u32, taille: (i32, i32), film: bool, ou: &Path) -> Vec<String> {
    let mut mots: Vec<String> = vec!["-q".into(), "pipewiresrc".into(), format!("path={noeud}")];
    if film {
        mots.insert(1, "-e".into());
        // Un écran immobile n'envoie rien : la dernière image se répète, pour que le film dure ce qu'il a duré.
        mots.extend(["do-timestamp=true", "keepalive-time=500", "resend-last=true"].map(String::from));
    } else {
        mots.push("num-buffers=1".into());
    }
    mots.extend(["!", "videoconvert"].map(String::from));
    // Le portail rend l'image telle que l'écran la reçoit : un écran tourné la rend couchée.
    if let Some(sens) = source.redresse {
        mots.extend(["!".into(), "videoflip".into(), format!("video-direction={sens}")]);
    }
    if let Some(zone) = &source.zone {
        let couchee = matches!(source.redresse, Some("90r" | "90l" | "ul-lr" | "ur-ll"));
        let taille = if couchee { (taille.1, taille.0) } else { taille };
        let [gauche, droite, haut, bas] = zone.marges(taille);
        mots.extend(["!".into(), "videocrop".into(), format!("left={gauche}"), format!("right={droite}")]);
        mots.extend([format!("top={haut}"), format!("bottom={bas}")]);
    }
    let fin: &[&str] = if film {
        // VP8 dans WebM : le seul couple de l'image sans brevet à payer (AUD-012).
        &[
            "!",
            "videoconvert",
            "!",
            "queue",
            "!",
            "vp8enc",
            "deadline=1",
            "cpu-used=8",
            "threads=4",
            "end-usage=cq",
            "cq-level=20",
            "target-bitrate=8000000",
            "!",
            "webmmux",
            "!",
            "filesink",
        ]
    } else {
        &["!", "pngenc", "!", "filesink"]
    };
    mots.extend(fin.iter().map(|m| (*m).to_owned()));
    mots.push(format!("location={}", ou.display()));
    mots
}

/// Le dossier Images de la personne, dans sa langue.
fn images() -> PathBuf {
    let maison = PathBuf::from(std::env::var_os("HOME").unwrap_or_default());
    let choisi = crate::systeme::preference("user-dirs.dirs").and_then(|t| dossier(&t, &maison));
    choisi.unwrap_or_else(|| maison.join("Images"))
}

fn dossier(texte: &str, maison: &Path) -> Option<PathBuf> {
    let valeur = texte.lines().find_map(|l| l.trim().strip_prefix("XDG_PICTURES_DIR="))?.trim_matches('"');
    Some(
        valeur
            .strip_prefix("$HOME")
            .map_or_else(|| PathBuf::from(valeur), |reste| maison.join(reste.trim_start_matches('/'))),
    )
}

/// Le nom d'une capture, pris avant d'ouvrir l'écran. Vide à la fin, il s'en va ; il n'est jamais à une autre.
struct Place(PathBuf);

impl Drop for Place {
    fn drop(&mut self) {
        if self.0.symlink_metadata().is_ok_and(|m| m.is_file() && m.len() == 0) {
            abib_etat::oter(&self.0);
        }
    }
}

/// Deux captures dans la même seconde ne s'écrasent pas, même quand l'autre n'a encore rien écrit (C1).
fn prendre(dossier: &Path, nom: &str, genre: &str) -> Issue<Place> {
    loop {
        let ou = libre(dossier, nom, genre);
        match std::fs::OpenOptions::new().write(true).create_new(true).open(&ou) {
            Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => {}
            issue => return issue.map(|_| Place(ou)).map_err(dit),
        }
    }
}

/// Un lien vers rien prend aussi la place.
fn libre(dossier: &Path, nom: &str, genre: &str) -> PathBuf {
    let candidats = (1..).map(|n| {
        dossier.join(if n == 1 { format!("{nom}.{genre}") } else { format!("{nom} ({n}).{genre}") })
    });
    candidats.into_iter().find(|c| c.symlink_metadata().is_err()).unwrap_or_default()
}

/// Une capture rangée.
#[derive(Clone, Debug)]
pub struct Rangee {
    ou: PathBuf,
    /// Le film s'est arrêté sans qu'on le demande.
    coupee: bool,
}

fn ranger(film: bool) -> Issue<Place> {
    let dossier = images();
    std::fs::create_dir_all(&dossier).map_err(dit)?;
    let quand = chrono::Local::now().format("%Y-%m-%d %H.%M.%S").to_string();
    let nom =
        textes().dire(if film { "prise-fichier-film" } else { "prise-fichier" }, &[("quand", quand.into())]);
    prendre(&dossier, &nom, if film { "webm" } else { "png" })
}

/// Ce qu'un film laisse. Coupé par un disque plein ou une fenêtre fermée, son début se lit encore.
fn film_range(ou: PathBuf, issue: Issue<()>) -> Issue<Rangee> {
    if ou.metadata().is_ok_and(|m| m.len() > 0) {
        return Ok(Rangee { ou, coupee: issue.is_err() });
    }
    // GStreamer crée le fichier avant de savoir s'il aura une image.
    abib_etat::oter(&ou);
    Err(issue.err().unwrap_or_else(|| "film vide".into()))
}

fn reussi(commande: &mut std::process::Command) -> Issue<()> {
    let issue = commande.stdin(Stdio::null()).stdout(Stdio::null()).status().map_err(dit)?;
    issue.success().then_some(()).ok_or_else(|| issue.to_string())
}

async fn hors_du_fil(mut commande: std::process::Command) -> Issue<()> {
    tokio::task::spawn_blocking(move || reussi(&mut commande)).await.map_err(dit)?
}

/// Le presse-papiers vit dans sa propre unité : la Barre peut redémarrer sans le vider.
async fn copier(fichier: &Path) -> Issue<()> {
    let mut commande = Outil::SystemdRun.commande();
    commande.args(["--user", "--quiet", "--collect", "-E", "WAYLAND_DISPLAY", "-p"]);
    commande.arg(format!("StandardInput=file:{}", fichier.display()));
    commande.args(["/usr/bin/wl-copy", "--foreground", "--type", "image/png"]);
    hors_du_fil(commande).await
}

/// Les flux d'image du portail. Leur nom est écrit en dur chez lui.
fn flux(objets: &str) -> Vec<u64> {
    let Ok(serde_json::Value::Array(objets)) = serde_json::from_str(objets) else { return Vec::new() };
    let nom = |o: &serde_json::Value| o.pointer("/info/props/node.name")?.as_str().map(str::to_owned);
    let du_portail = objets.iter().filter(|o| nom(o).as_deref() == Some("cosmic-screencast"));
    du_portail.filter_map(|o| o.get("id")?.as_u64()).collect()
}

async fn lire_les_flux() -> Issue<Vec<u64>> {
    let lire = || Outil::PwDump.commande().arg("--no-colors").stdin(Stdio::null()).output();
    let rendu = tokio::task::spawn_blocking(lire).await.map_err(dit)?.map_err(dit)?;
    let texte = String::from_utf8_lossy(&rendu.stdout);
    // Une réponse coupée n'est pas « aucun flux ».
    let entiere = rendu.status.success() && serde_json::from_str::<Vec<serde_json::Value>>(&texte).is_ok();
    entiere.then(|| flux(&texte)).ok_or("PipeWire muet".into())
}

async fn couper(flux: u64) {
    let mut commande = Outil::PwCli.commande();
    commande.args(["destroy", &flux.to_string()]).stderr(Stdio::null());
    #[expect(clippy::let_underscore_must_use, reason = "déjà parti : c'est l'état voulu")]
    let _ = hors_du_fil(commande).await;
}

/// Rien ne relie un flux à sa session, et une session peut encore n'être qu'une question, sans flux.
/// Le partage n'est fini que si un flux est vraiment parti, et si chaque reste a sa session.
fn est_fini(avant: usize, restes: usize, permis: usize) -> bool {
    restes == 0 || (restes < avant && restes <= permis)
}

/// Ce qui partage : les flux de PipeWire, et les sessions du portail.
struct Vus {
    flux: Vec<u64>,
    sessions: Vec<String>,
}

/// C'est bien celle-ci qui est partie, et son flux avec. Une autre qui finit au même moment brouille la preuve : alors
/// on ne conclut pas.
fn prouve(session: &str, avant: &Vus, apres: &Vus) -> bool {
    let partis = avant.flux.iter().filter(|f| !apres.flux.contains(f)).count();
    let nouveaux = apres.flux.iter().filter(|f| !avant.flux.contains(f)).count();
    let voulues = avant.sessions.iter().filter(|s| *s != session);
    partis == 1 && nouveaux == 0 && voulues.eq(apres.sessions.iter())
}

/// Finit un partage, et le vérifie. Le portail oublie la session, mais son flux continue (ADR-051).
pub async fn finir(bus: &Connection, session: &str) -> Issue<()> {
    // PipeWire muet : aucun flux ne semblera parti, donc tout se coupe.
    let sessions = |p: &[(String, String)]| p.iter().map(|(s, _)| s.clone()).collect::<Vec<_>>();
    let avant =
        Vus { flux: lire_les_flux().await.unwrap_or_default(), sessions: sessions(&partages(bus).await) };
    let ferme = fermer(bus, session).await.is_ok();
    tokio::time::sleep(PARTI).await;
    let encore = partages(bus).await;
    let permis = encore.len() + enfants(bus, &format!("{SESSIONS}/abib")).await.len();
    let apres = Vus { flux: lire_les_flux().await?, sessions: sessions(&encore) };
    let compte = est_fini(avant.flux.len(), apres.flux.len(), permis);
    if compte && (apres.flux.is_empty() || ferme && prouve(session, &avant, &apres)) {
        return Ok(());
    }
    let restes = apres.flux;
    // Dans le doute, plus personne ne regarde.
    for (autre, _) in encore {
        #[expect(clippy::let_underscore_must_use, reason = "déjà fermée : c'est l'état voulu")]
        let _ = fermer(bus, &autre).await;
    }
    for un in restes {
        couper(un).await;
    }
    lire_les_flux().await?.is_empty().then_some(()).ok_or_else(|| "un flux résiste".into())
}

/// PipeWire dit la fin une fraction de seconde plus tard. Avant, une annonce se croirait encore filmée.
async fn rendre_l_ecran(bus: &Connection, noeud: u32) {
    #[expect(clippy::let_underscore_must_use, reason = "déjà fermée : c'est l'état voulu")]
    let _ = fermer(bus, LA_NOTRE).await;
    couper(noeud.into()).await;
    tokio::time::sleep(Duration::from_millis(200)).await;
}

async fn image(source: Source) -> Issue<Rangee> {
    tokio::time::sleep(CACHEE).await;
    let bus = zbus::connection::Builder::session()
        .method_timeout(std::time::Duration::from_secs(25))
        .build()
        .await
        .map_err(dit)?;
    // Avant d'ouvrir l'écran : sans dossier, personne ne le rendrait.
    let place = ranger(false)?;
    let ou = place.0.clone();
    let (noeud, taille) = ouvrir(&bus, &source, false).await?;
    let mut commande = Outil::GstLaunch.commande();
    commande.args(chaine(&source, noeud, taille, false, &ou));
    let issue = hors_du_fil(commande).await;
    rendre_l_ecran(&bus, noeud).await;
    if issue.is_err() {
        // Une moitié d'image ne garde pas le nom d'une capture.
        abib_etat::oter(&ou);
    }
    issue?;
    if let Err(erreur) = copier(&ou).await {
        eprintln!("presse-papiers : {erreur}");
    }
    Ok(Rangee { ou, coupee: false })
}

/// Finit quand on l'arrête, ou quand la fenêtre filmée se ferme. Le film a sa mémoire à lui.
async fn filmer(source: Source) -> Issue<Rangee> {
    tokio::time::sleep(CACHEE).await;
    let bus = zbus::connection::Builder::session()
        .method_timeout(std::time::Duration::from_secs(25))
        .build()
        .await
        .map_err(dit)?;
    let place = ranger(true)?;
    let ou = place.0.clone();
    let (noeud, taille) = ouvrir(&bus, &source, true).await?;
    let mut commande = Outil::SystemdRun.commande();
    commande
        .args(["--user", "--quiet", "--collect", "--wait", "--expand-environment=no"])
        .arg(format!("--unit={FILM}"));
    commande.args(["-p", "KillSignal=SIGINT", "-p", "MemoryMax=1G", "-p", "SystemCallArchitectures=native"]);
    commande.arg("/usr/bin/gst-launch-1.0").args(chaine(&source, noeud, taille, true, &ou));
    let issue = hors_du_fil(commande).await;
    rendre_l_ecran(&bus, noeud).await;
    film_range(ou, issue)
}

/// Un film laissé par une Barre tombée : personne ne pourrait plus l'arrêter.
pub fn nettoyer() {
    #[expect(clippy::let_underscore_must_use, reason = "aucun film laissé : c'est l'état voulu")]
    let _ =
        Outil::Systemctl.commande().args(["--user", "--quiet", "stop", FILM]).stderr(Stdio::null()).status();
}

/// Un partage en cours : le chemin de sa session, et l'application qui l'a demandé.
pub async fn partages(bus: &Connection) -> Vec<(String, String)> {
    let mut trouves = Vec::new();
    for demandeur in enfants(bus, SESSIONS).await.into_iter().filter(|d| d != "abib") {
        let application = application(bus, &demandeur).await.unwrap_or_default();
        for jeton in enfants(bus, &format!("{SESSIONS}/{demandeur}")).await {
            trouves.push((format!("{SESSIONS}/{demandeur}/{jeton}"), application.clone()));
        }
    }
    trouves
}

async fn enfants(bus: &Connection, chemin: &str) -> Vec<String> {
    let interface = Some("org.freedesktop.DBus.Introspectable");
    let Ok(reponse) = bus.call_method(Some(PORTAIL), chemin, interface, "Introspect", &()).await else {
        return Vec::new();
    };
    reponse.body().deserialize::<String>().map_or_else(|_| Vec::new(), |xml| noeuds(&xml))
}

fn noeuds(xml: &str) -> Vec<String> {
    let noms = xml.split("<node name=\"").skip(1).filter_map(|r| r.split_once('"'));
    noms.map(|(nom, _)| nom.to_owned()).collect()
}

/// Le portail range chaque session sous le nom de celui qui l'a demandée : `:1.42` devient `1_42`.
async fn application(bus: &Connection, demandeur: &str) -> Option<String> {
    let nom = format!(":{}", demandeur.replace('_', "."));
    let service = "org.freedesktop.DBus";
    let methode = "GetConnectionUnixProcessID";
    let reponse = bus.call_method(Some(service), "/org/freedesktop/DBus", Some(service), methode, &nom);
    let numero: u32 = reponse.await.ok()?.body().deserialize().ok()?;
    let groupe = std::fs::read_to_string(format!("/proc/{numero}/cgroup")).ok()?;
    let de_l_unite = groupe.trim().rsplit('/').find_map(abib_machine::application_de);
    de_l_unite.or_else(|| Some(std::fs::read_to_string(format!("/proc/{numero}/comm")).ok()?.trim().into()))
}

impl Bureau {
    pub fn suivre_les_ecrans(&mut self, evenement: OutputEvent, sortie: Ecran) {
        self.prise.ecrans.retain(|e| e.sortie != sortie.sortie);
        if !matches!(evenement, OutputEvent::Removed) {
            self.prise.ecrans.push(sortie);
            self.prise.ecrans.sort_by(|a, b| a.nom.cmp(&b.nom));
            // Le plus bas : la Barre agrandie doit y tenir aussi.
            let bas = self.prise.ecrans.iter().map(|e| e.taille.1).fold(f64::INFINITY, f64::min);
            self.barre.mesurer_hauteur(bas);
        }
    }

    /// La taille de l'écran qui porte la Barre, et ses vrais pixels par pixel.
    pub fn sous_la_barre(&self) -> Option<((f64, f64), f64)> {
        let (largeur, _) = self.barre.surface();
        let mien = self.prise.ecrans.iter().find(|e| (e.taille.0 - largeur).abs() < 1.0);
        mien.or(self.prise.ecrans.first()).map(|e| (e.taille, e.facteur))
    }

    pub fn sorties(&self) -> Vec<IcedOutput> {
        self.prise.ecrans.iter().map(|e| IcedOutput::Output(e.sortie.clone())).collect()
    }

    /// L'écran de la fenêtre de devant.
    fn ecran_devant(&self) -> usize {
        let devant = self.fenetres.iter().find(|f| f.active);
        devant.and_then(|f| self.prise.ecrans.iter().position(|e| f.ecrans.contains(&e.nom))).unwrap_or(0)
    }

    /// `Impr` : le menu des captures, ou la fin du film.
    pub fn capturer(&mut self) -> Task<Message> {
        if self.barre.film {
            // Le menu n'a pas lieu d'être : le clavier déjà pris se rend.
            self.barre.refermer();
            self.ouverte = true;
            return Task::batch([self.accorder(), self.arreter_le_film()]);
        }
        self.menu_de_prise(false)
    }

    pub fn menu_de_prise(&mut self, film: bool) -> Task<Message> {
        let t = textes();
        let devant = self.ecran_devant();
        self.prise.nommes = self.prise.ecrans.iter().map(|e| e.nom.clone()).collect();
        self.nommees = self.fenetres.iter().map(|f| f.identifiant.clone()).collect();
        let mut menu = Vec::new();
        let seul = self.prise.ecrans.len() < 2;
        let mut ecrans: Vec<usize> = (0..self.prise.ecrans.len()).collect();
        ecrans.sort_by_key(|i| *i != devant);
        for i in ecrans {
            let nom = self.prise.ecrans.get(i).map(|e| e.nom.clone()).unwrap_or_default();
            let mot = if seul {
                t.dire("prise-ecran", &[])
            } else {
                t.dire("prise-ecran-nom", &[("nom", nom.into())])
            };
            menu.push((Geste::Prendre(Cible::Ecran(i), film), mot));
        }
        menu.push((Geste::Prendre(Cible::Zone(devant), film), t.dire("prise-zone", &[])));
        let mut fenetres: Vec<_> = (0..self.fenetres.len()).collect();
        fenetres.retain(|i| self.fenetres.get(*i).is_some_and(|f| !f.reduite));
        fenetres.sort_by_key(|i| self.fenetres.get(*i).is_none_or(|f| !f.active));
        for i in fenetres.into_iter().take(NOMMEES) {
            let titre = self.fenetres.get(i).map(|f| f.titre.clone()).unwrap_or_default();
            menu.push((
                Geste::Prendre(Cible::Fenetre(i), film),
                t.dire("prise-fenetre", &[("titre", titre.into())]),
            ));
        }
        menu.push((Geste::Filmer(!film), t.dire(if film { "prise-photo" } else { "prise-filmer" }, &[])));
        let nom = t.dire(if film { "prise-titre-film" } else { "prise-titre" }, &[]);
        self.barre.ouvrir_le_menu(menu, nom);
        // `Impr` puis Entrée : tout l'écran.
        self.barre.tiroir.vise = Some(0);
        self.accorder()
    }

    /// Le menu est déjà refermé.
    pub fn prendre(&mut self, cible: Cible, film: bool) -> Task<Message> {
        let ecran = |i| {
            let i = crate::menu::retrouver(
                &self.prise.nommes,
                i,
                self.prise.ecrans.iter().map(|e| e.nom.as_str()),
            )?;
            self.prise.ecrans.get(i).cloned()
        };
        let source = match cible {
            Cible::Zone(i) => return self.choisir_la_zone(ecran(i), film),
            Cible::Ecran(i) => Self::source_ecran(ecran(i).as_ref(), None),
            Cible::Fenetre(i) => {
                let fenetre = self.nommee(i).and_then(|_| self.nommees.get(i).cloned());
                Source { ecran: None, fenetre, zone: None, redresse: None }
            }
        };
        self.commencer(source, film)
    }

    fn source_ecran(ecran: Option<&Ecran>, zone: Option<Zoneur>) -> Source {
        let redresse = ecran.and_then(|e| e.redresse);
        Source { ecran: ecran.map(|e| e.nom.clone()), fenetre: None, zone, redresse }
    }

    fn commencer(&mut self, source: Source, film: bool) -> Task<Message> {
        if source.ecran.is_none() && source.fenetre.is_none() {
            return self.dire_la_prise(Err("rien à prendre".into()));
        }
        // Une fenêtre se lit seule : la Barre n'y est pas, elle peut rester.
        self.barre.cachee = source.fenetre.is_none();
        self.barre.film = film;
        self.barre.annoncer(None);
        crate::captures::prevenir(true);
        let suite = if film {
            Task::perform(filmer(source), |issue| cosmic::Action::App(Message::Prise(issue)))
        } else {
            Task::perform(image(source), |issue| cosmic::Action::App(Message::Prise(issue)))
        };
        Task::batch([self.accorder(), suite])
    }

    pub fn arreter_le_film(&self) -> Task<Message> {
        self.commander(Ordre::FinirFilm);
        Task::none()
    }

    pub fn dire_la_prise(&mut self, issue: Issue<Rangee>) -> Task<Message> {
        let film = std::mem::take(&mut self.barre.film);
        self.barre.cachee = false;
        self.prise.revenue = false;
        // Une autre application regarde peut-être encore.
        crate::captures::prevenir(self.barre.signes.regarde());
        let t = textes();
        let (cle, sous) = match (&issue, film) {
            (Ok(_), false) => ("prise-rangee", "prise-rangee-dit"),
            (Ok(prise), true) if prise.coupee => ("prise-film-coupe", "prise-film-coupe-dit"),
            (Ok(_), true) => ("prise-film-range", "prise-film-dit"),
            (Err(erreur), _) => {
                eprintln!("capture : {erreur}");
                ("prise-ratee", "prise-ratee-dit")
            }
        };
        let id = if issue.is_ok() { RANGEE } else { 0 };
        self.prise.derniere = issue.ok().map(|p| p.ou).or(self.prise.derniere.take());
        let suite = self.annoncer(Annonce {
            id,
            application: String::new(),
            titre: t.dire(cle, &[]),
            corps: t.dire(sous, &[]),
            importante: false,
        });
        Task::batch([self.accorder(), suite])
    }

    /// La Barre cachée revient quand la souris touche le bord, et repart avec elle.
    pub fn chercher_la_barre(&mut self, touchee: bool) -> Task<Message> {
        let change = self.barre.film && if touchee { self.barre.cachee } else { self.prise.revenue };
        if !change {
            return Task::none();
        }
        (self.barre.cachee, self.prise.revenue) = (!touchee, touchee);
        self.accorder()
    }

    pub fn montrer_la_prise(&mut self) {
        if let Some(chemin) = self.prise.derniere.clone() {
            self.commander(Ordre::Ouvrir(chemin));
        }
    }

    // --- La zone

    pub fn zone_ouverte(&self) -> bool {
        self.prise.zone.is_some()
    }

    pub fn voile(&self, id: window::Id) -> Option<&Zoneur> {
        self.prise.zone.as_ref().filter(|(_, surface, ..)| *surface == id).map(|(z, ..)| z)
    }

    fn choisir_la_zone(&mut self, ecran: Option<Ecran>, film: bool) -> Task<Message> {
        let Some(ecran) = ecran else {
            return self.dire_la_prise(Err("aucun écran".into()));
        };
        let id = window::Id::unique();
        let surface = get_layer_surface(SctkLayerSurfaceSettings {
            id,
            layer: Layer::Overlay,
            // Le clavier est déjà tenu par le fil qui le lit.
            keyboard_interactivity: KeyboardInteractivity::None,
            anchor: Anchor::all(),
            output: IcedOutput::Output(ecran.sortie.clone()),
            namespace: "abib-zone".into(),
            size: Some((None, None)),
            size_limits: Limits::NONE,
            exclusive_zone: -1,
            ..Default::default()
        });
        self.prise.zone = Some((Zoneur::nouveau(ecran.taille), id, ecran, film));
        self.barre.cachee = true;
        self.barre.annoncer(None);
        Task::batch([self.accorder(), surface])
    }

    pub fn regler_la_zone(&mut self, geste: Result<&crate::clavier::Frappe, GesteZone>) -> Task<Message> {
        let Some((zoneur, ..)) = &mut self.prise.zone else { return Task::none() };
        let fin = match geste {
            Ok(frappe) => zoneur.frapper(frappe),
            Err(souris) => zoneur.pointer(souris),
        };
        match fin {
            None => Task::none(),
            Some(Fin::Annuler) => self.quitter_la_zone(),
            Some(Fin::Prendre) => {
                let Some((zoneur, id, vu, film)) = self.prise.zone.take() else { return Task::none() };
                // Un écran débranché, tourné ou d'une autre taille : le cadre ne désigne plus la même chose.
                let pareil =
                    |e: &&Ecran| e.nom == vu.nom && e.taille == vu.taille && e.redresse == vu.redresse;
                let ecran = self.prise.ecrans.iter().find(pareil).cloned();
                let suite = self.commencer(Self::source_ecran(ecran.as_ref(), Some(zoneur)), film);
                Task::batch([destroy_layer_surface(id), suite])
            }
        }
    }

    pub fn quitter_la_zone(&mut self) -> Task<Message> {
        let Some((_, id, ..)) = self.prise.zone.take() else { return Task::none() };
        self.barre.cachee = false;
        Task::batch([destroy_layer_surface(id), self.accorder()])
    }
}

/// L'inverse de ce que le compositeur fait à l'image pour un écran tourné ou renversé.
const fn redresser(sens: Transform) -> Option<&'static str> {
    Some(match sens {
        Transform::_90 => "90r",
        Transform::_180 => "180",
        Transform::_270 => "90l",
        Transform::Flipped => "horiz",
        Transform::Flipped90 => "ul-lr",
        Transform::Flipped180 => "vert",
        Transform::Flipped270 => "ur-ll",
        _ => return None,
    })
}

/// Ce que la connexion qui dessine dit d'un écran.
/// L'échelle d'un écran, au 120e près comme dans le protocole. Un écran tourné échange ses deux côtés.
fn facteur((vl, vh): (i32, i32), (l, h): (i32, i32)) -> f64 {
    let part = f64::from(vl.max(vh)) / f64::from(l.max(h).max(1));
    ((part * 120.0).round() / 120.0).clamp(0.5, 8.0)
}

pub fn ecran(
    evenement: &OutputEvent,
    sortie: cosmic::cctk::wayland_client::protocol::wl_output::WlOutput,
) -> Option<Ecran> {
    let vide = Ecran { sortie, nom: String::new(), taille: (0.0, 0.0), facteur: 1.0, redresse: None };
    let info = match evenement {
        OutputEvent::Created(info) => info.as_ref()?,
        OutputEvent::InfoUpdate(info) => info,
        OutputEvent::Removed => return Some(vide),
    };
    let (l, h) = info.logical_size?;
    let vrais = info.modes.iter().find(|m| m.current).map_or((l, h), |m| m.dimensions);
    Some(Ecran {
        facteur: facteur(vrais, (l, h)),
        nom: info.name.clone()?,
        taille: (l.into(), h.into()),
        redresse: redresser(info.transform),
        ..vide
    })
}

#[cfg(test)]
mod essais {
    use super::*;

    #[test]
    fn l_echelle_d_un_ecran_vient_de_ses_vrais_pixels() {
        for (vrais, points, attendu) in [
            ((1920, 1080), (1920, 1080), 1.0),
            ((2560, 1440), (2048, 1152), 1.25),
            ((1366, 768), (1093, 614), 1.25),
            ((3840, 2160), (2560, 1440), 1.5),
            ((1920, 1080), (720, 1280), 1.5),
        ] {
            assert!((facteur(vrais, points) - attendu).abs() < 0.001, "{vrais:?} {points:?}");
        }
    }

    #[test]
    fn le_dossier_images_suit_la_langue_de_la_personne() {
        let maison = Path::new("/home/awa");
        let lu = |t: &str| dossier(t, maison);
        assert_eq!(lu("XDG_PICTURES_DIR=\"$HOME/Pictures\"\n"), Some("/home/awa/Pictures".into()));
        assert_eq!(lu("# rien\nXDG_PICTURES_DIR=\"/data/photos\""), Some("/data/photos".into()));
        assert_eq!(lu("XDG_MUSIC_DIR=\"$HOME/Musique\""), None);
    }

    #[test]
    fn une_capture_n_en_ecrase_pas_une_autre() {
        let dossier = std::env::temp_dir().join(format!("abib-prise-{}", std::process::id()));
        std::fs::create_dir_all(&dossier).unwrap();
        std::fs::write(libre(&dossier, "Capture", "png"), "1").unwrap();
        assert_eq!(libre(&dossier, "Capture", "png"), dossier.join("Capture (2).png"));
        std::fs::remove_dir_all(dossier).unwrap();
    }

    #[test]
    fn c1_une_capture_ratee_n_emporte_pas_celle_d_a_cote() {
        let dossier = std::env::temp_dir().join(format!("abib-places-{}", std::process::id()));
        std::fs::create_dir_all(&dossier).unwrap();
        std::os::unix::fs::symlink("/absent", dossier.join("Capture.png")).unwrap();
        let (une, deux) =
            (prendre(&dossier, "Capture", "png").unwrap(), prendre(&dossier, "Capture", "png").unwrap());
        let (la, ici) = (une.0.clone(), deux.0.clone());
        assert_ne!(la, ici);
        std::fs::write(&la, "image").unwrap();
        drop(deux);
        drop(une);
        assert!(!ici.exists() && std::fs::read(&la).unwrap() == b"image");
        assert!(prendre(&dossier.join("absent"), "Capture", "png").is_err());
        std::fs::remove_dir_all(dossier).unwrap();
    }

    #[test]
    fn le_choix_a_la_forme_que_le_portail_relit() {
        let ecrit = choix(vec!["eDP-1"], vec![]);
        assert_eq!(ecrit.value_signature().to_string(), "(suv)");
        let Variant::Structure(champs) = &ecrit else { panic!("une structure") };
        let dedans = champs.fields().last().unwrap();
        // Un seul étage : deux, et le portail ouvre son dialogue.
        let Variant::Variant(dedans) = dedans else { panic!("{dedans:?}") };
        assert_eq!(dedans.value_signature().to_string(), "(asas)");
    }

    #[test]
    fn seuls_les_flux_du_portail_se_coupent() {
        let objets = r#"[{"id":34,"info":{"props":{"node.name":"cosmic-screencast"}}},
            {"id":35,"info":{"props":{"node.name":"alsa_input"}}},{"id":36,"info":null},{"id":37}]"#;
        assert_eq!(flux(objets), [34]);
        assert!(flux("").is_empty());
    }

    #[test]
    fn aud_s4_un_partage_n_est_fini_que_si_son_flux_est_parti() {
        assert!(est_fini(1, 0, 0));
        assert!(est_fini(2, 1, 1), "l'autre partage continue");
        assert!(!est_fini(1, 1, 1), "une question en attente ne couvre pas le flux resté");
        assert!(!est_fini(3, 2, 1));
        assert!(!est_fini(0, 1, 1), "PipeWire était muet");
    }

    #[test]
    fn aud_s4_la_fin_d_un_autre_partage_ne_prouve_rien() {
        let vus = |flux: &[u64], sessions: &[&str]| Vus {
            flux: flux.to_vec(),
            sessions: sessions.iter().map(|s| (*s).to_owned()).collect(),
        };
        let avant = vus(&[4, 7], &["a", "b"]);
        assert!(prouve("a", &avant, &vus(&[7], &["b"])));
        assert!(!prouve("a", &avant, &vus(&[4], &["a"])), "b a fini, a regarde encore");
        assert!(!prouve("a", &avant, &vus(&[4], &[])), "les deux sessions sont parties, un flux reste");
        assert!(!prouve("a", &avant, &vus(&[4, 7], &["b"])));
        assert!(!prouve("a", &avant, &vus(&[7, 9], &["b"])), "un neuf est arrivé");
    }

    #[test]
    fn un_film_coupe_le_dit() {
        let ou = std::env::temp_dir().join(format!("abib-film-{}.webm", std::process::id()));
        std::fs::write(&ou, "début").unwrap();
        assert!(film_range(ou.clone(), Err("disque plein".into())).unwrap().coupee);
        assert!(!film_range(ou.clone(), Ok(())).unwrap().coupee);
        std::fs::write(&ou, "").unwrap();
        assert!(film_range(ou.clone(), Err("rien".into())).is_err());
        assert!(!ou.exists());
    }

    #[test]
    fn les_sessions_du_portail_se_lisent() {
        let xml = r#"<node><interface name="x"/><node name="1_42"/><node name="abib"/></node>"#;
        assert_eq!(noeuds(xml), ["1_42", "abib"]);
    }
}

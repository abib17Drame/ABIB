// SPDX-License-Identifier: GPL-3.0-or-later
//! Au-delà du Wi-Fi : la fiche du réseau en cours, les tunnels et le partage de connexion (RES-007 à RES-012).
use std::path::{Path, PathBuf};
use std::process::Command;

use abib_machine::Outil;
use abib_widgets::page::{Bouton, Controle, Ligne};
use abib_widgets::{Dire, Geste, Page, Suite};

use crate::jeton::Jeton;
use crate::reglages::Message;
use crate::services::{Services, champs};

abib_textes::textes!("connexions");

/// Le nom, puis les adresses avec le nom que le certificat doit porter (RES-008).
const NOMS: [(&str, &str); 5] = [
    ("dns-reseau", ""),
    ("dns-quad9", "9.9.9.9#dns.quad9.net 2620:fe::fe#dns.quad9.net"),
    ("dns-cloudflare", "1.1.1.1#cloudflare-dns.com 2606:4700:4700::1111#cloudflare-dns.com"),
    ("dns-dns4eu", "86.54.11.1#protective.joindns4.eu 2a13:1001::86:54:11:1#protective.joindns4.eu"),
    // FAM-005 : écarte aussi les sites pour adultes.
    ("dns-famille", "1.1.1.3#family.cloudflare-dns.com 2606:4700:4700::1113#family.cloudflare-dns.com"),
];
const CONFIANCE: &str = "abib-confiance";
const TUNNEL: &str = "abib-tunnel";
const STRICT: &str = "abib-strict";
const DUREES: [(&str, &str); 3] = [("point-1h", "1h"), ("point-4h", "4h"), ("point-session", "")];

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum Quoi {
    Fiche(String),
    Confiance,
    Noms,
    Montrer,
    Oublier,
    Tunnel(String),
    Retirer(String),
    Importer,
    Fichier(PathBuf),
    Strict,
    Liberer,
    Partager,
    Duree,
    Arreter,
    Retour,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(crate) struct Lien {
    uuid: String,
    nom: String,
    genre: String,
    actif: bool,
    zone: String,
    noms: String,
}

impl Lien {
    fn tunnel(&self) -> bool {
        ["wireguard", "vpn"].contains(&self.genre.as_str())
    }

    fn sans_fil(&self) -> bool {
        self.genre == "802-11-wireless"
    }
}

/// Le nom et le mot de passe d'un réseau, prêts à montrer.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Carte {
    nom: String,
    passe: String,
}

#[derive(Clone, Debug)]
pub(crate) enum Reponse {
    /// Les liens, puis vrai si rien ne sort hors du tunnel.
    Lus(Vec<Lien>, Blocage),
    /// La demande, puis le réseau et son mot de passe.
    Carte(Jeton, Carte),
    Point(Option<Carte>),
    /// La clé du mot, puis réussite.
    Fait(&'static str, bool),
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
enum Vue {
    #[default]
    Rien,
    Fiche,
    Importer,
    Partager,
}

#[derive(Debug, Default)]
pub(crate) struct Connexions {
    vue: Vue,
    liens: Vec<Lien>,
    ici: Option<String>,
    carte: Option<Carte>,
    /// Qui attend un mot de passe. Il change dès que la fiche se quitte.
    montre: Jeton,
    point: Option<Carte>,
    duree: usize,
    strict_en_cours: bool,
    strict: Blocage,
    attend: bool,
    mot: String,
    rate: bool,
}

fn dire(cle: &str) -> String {
    textes().dire(cle, &[])
}

/// Le texte que lit l'appareil photo d'un téléphone. Cinq signes y ont un sens à eux.
fn texte_du_carre(carte: &Carte) -> String {
    let proteger = |t: &str| {
        t.chars().fold(String::new(), |mut s, c| {
            if "\\;,:\"".contains(c) {
                s.push('\\');
            }
            s.push(c);
            s
        })
    };
    if carte.passe.is_empty() {
        return format!("WIFI:T:nopass;S:{};;", proteger(&carte.nom));
    }
    format!("WIFI:T:WPA;S:{};P:{};;", proteger(&carte.nom), proteger(&carte.passe))
}

/// Une rangée de cases par ligne. `None` : trop long pour un carré lisible.
fn carre(texte: &str) -> Option<(usize, Vec<bool>)> {
    let code = qrcodegen::QrCode::encode_text(texte, qrcodegen::QrCodeEcc::Medium).ok()?;
    let cote = code.size();
    let cases = (0..cote).flat_map(|y| (0..cote).map(move |x| (x, y))).map(|(x, y)| code.get_module(x, y));
    Some((usize::try_from(cote).ok()?, cases.collect()))
}

fn liens() -> Vec<Lien> {
    let liste = Outil::Nmcli.lire(&["-t", "-f", "UUID,TYPE,ACTIVE,NAME", "connection", "show"]);
    let un = |ligne: &str| {
        let champs = champs(ligne);
        let [uuid, genre, actif, nom] = champs.as_slice() else { return None };
        let lien = Lien {
            uuid: uuid.clone(),
            nom: nom.clone(),
            genre: genre.clone(),
            actif: actif == "yes",
            ..Lien::default()
        };
        let utile = lien.tunnel() || lien.actif && !["loopback", "bridge", "tun"].contains(&genre.as_str());
        if !utile {
            return None;
        }
        // L'uuid d'abord : une première ligne vide serait rognée.
        let quoi = "connection.uuid,connection.zone,ipv4.dns";
        let detail = Outil::Nmcli.lire(&["-g", quoi, "connection", "show", uuid]).unwrap_or_default();
        let mut lignes = detail.lines().skip(1).map(str::to_owned);
        Some(Lien {
            zone: lignes.next().unwrap_or_default(),
            noms: lignes.next().unwrap_or_default(),
            ..lien
        })
    };
    liste.unwrap_or_default().lines().filter_map(un).collect()
}

/// Le blocage hors du VPN, tel qu'il s'applique et tel qu'il est réglé.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) enum Blocage {
    #[default]
    Leve,
    Pose,
    /// Réglé et pas appliqué, ou l'inverse.
    Douteux,
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct Politique {
    cible: String,
    regles: std::collections::BTreeSet<String>,
}

/// Ce que rend `firewall-cmd --info-policy`.
fn lire_la_politique(texte: &str) -> Option<Politique> {
    let cible = texte.lines().find_map(|l| l.trim().strip_prefix("target:"))?.trim().to_owned();
    // « abib-strict (active, disabled) » : posée, mais débranchée.
    let debranchee = texte.lines().next().is_some_and(|l| l.contains("disabled"));
    let regles = texte.lines().map(str::trim).filter(|l| l.starts_with("rule ")).map(str::to_owned).collect();
    Some(Politique { cible: if debranchee { "CONTINUE".into() } else { cible }, regles })
}

fn politique_lue(permanente: bool) -> Option<Politique> {
    let quoi = format!("--info-policy={STRICT}");
    let mots = ["--permanent", quoi.as_str()];
    let mots = if permanente { &mots } else { mots.get(1..)? };
    lire_la_politique(&Outil::FirewallCmd.lire(mots)?)
}

fn juger(appliquee: Option<&Politique>, reglee: Option<&Politique>) -> Blocage {
    let bloque = |p: Option<&Politique>| p.is_some_and(|p| p.cible == "DROP");
    match (bloque(appliquee), bloque(reglee)) {
        (false, false) => Blocage::Leve,
        (true, true) if appliquee == reglee => Blocage::Pose,
        _ => Blocage::Douteux,
    }
}

fn blocage() -> Blocage {
    juger(politique_lue(false).as_ref(), politique_lue(true).as_ref())
}

/// Les serveurs d'un fichier de tunnel : hôte, port, protocole.
fn serveurs(texte: &str, wireguard: bool) -> Vec<(String, u16, &'static str)> {
    let mut trouves = Vec::new();
    let udp_par_defaut = !texte.lines().any(|l| l.trim().starts_with("proto tcp"));
    for ligne in texte.lines().map(str::trim) {
        if wireguard {
            let Some(valeur) = ligne.strip_prefix("Endpoint").map(|r| r.trim_start_matches([' ', '=']))
            else {
                continue;
            };
            if let Some((hote, port)) = valeur.trim().rsplit_once(':')
                && let Ok(port) = port.parse()
            {
                trouves.push((hote.trim_matches(['[', ']']).to_owned(), port, "udp"));
            }
        } else if let Some(reste) = ligne.strip_prefix("remote ") {
            let mut mots = reste.split_whitespace();
            let Some(hote) = mots.next() else { continue };
            let port = mots.next().and_then(|p| p.parse().ok()).unwrap_or(1194);
            let proto = match mots.next() {
                Some(p) if p.starts_with("tcp") => "tcp",
                Some(_) => "udp",
                None if udp_par_defaut => "udp",
                None => "tcp",
            };
            trouves.push((hote.to_owned(), port, proto));
        }
    }
    trouves
}

/// Le même fichier, avec des adresses à la place des noms : une fois tout bloqué, aucun nom ne se résout.
fn avec_adresses(texte: &str, adresses: &[(String, String)]) -> String {
    let remplacer = |ligne: &str| {
        let debut = ligne.trim_start();
        if !debut.starts_with("Endpoint") && !debut.starts_with("remote ") {
            return ligne.to_owned();
        }
        adresses.iter().fold(ligne.to_owned(), |l, (nom, adresse)| {
            let adresse = if adresse.contains(':') && debut.starts_with("Endpoint") {
                format!("[{adresse}]")
            } else {
                adresse.clone()
            };
            l.replace(nom, &adresse)
        })
    };
    texte.lines().map(remplacer).collect::<Vec<_>>().join("\n") + "\n"
}

fn regle(adresse: &str, port: u16, proto: &str) -> String {
    let famille = if adresse.contains(':') { "ipv6" } else { "ipv4" };
    format!(
        "rule family=\"{famille}\" destination address=\"{adresse}\" port port=\"{port}\" protocol=\"{proto}\" accept"
    )
}

fn politique(ordres: &[String]) -> Result<(), String> {
    let mut mots = vec!["--permanent", "--policy", STRICT];
    mots.extend(ordres.iter().map(String::as_str));
    Outil::FirewallCmd.faire(&mots)
}

/// Bloque tout hors du tunnel, noms compris (RES-S4). Permanent : un redémarrage ne rouvre rien. Un échec remet ce qui
/// était réglé avant.
fn bloquer(regles: &[String]) -> Result<(), String> {
    let avant = politique_lue(true).ok_or("pare-feu muet")?;
    let issue = poser("DROP", regles).and_then(|()| {
        // Le pare-feu dit ce qu'il applique, pas seulement ce qu'on lui a demandé.
        (blocage() == Blocage::Pose).then_some(()).ok_or_else(|| "blocage sans effet".into())
    });
    issue.inspect_err(|_| {
        let regles: Vec<String> = avant.regles.into_iter().collect();
        if let Err(e) = poser(&avant.cible, &regles) {
            eprintln!("pare-feu, retour : {e}");
        }
    })
}

fn poser(cible: &str, regles: &[String]) -> Result<(), String> {
    oublier_les_regles()?;
    let mut ordres: Vec<String> = regles.iter().map(|r| format!("--add-rich-rule={r}")).collect();
    ordres.dedup();
    if !ordres.is_empty() {
        politique(&ordres)?;
    }
    politique(&[format!("--set-target={cible}")])?;
    Outil::FirewallCmd.faire(&["--reload"])
}

/// Les adresses du VPN d'avant : un seul tunnel strict à la fois.
fn oublier_les_regles() -> Result<(), String> {
    let reglee = politique_lue(true).ok_or("pare-feu muet")?;
    let ordres: Vec<String> = reglee.regles.iter().map(|r| format!("--remove-rich-rule={r}")).collect();
    if ordres.is_empty() { Ok(()) } else { politique(&ordres) }
}

fn liberer() -> Result<(), String> {
    poser("CONTINUE", &[])?;
    (blocage() == Blocage::Leve).then_some(()).ok_or_else(|| "blocage encore là".into())
}

fn importer(fichier: &Path, rien_dehors: bool) -> Result<&'static str, &'static str> {
    use std::net::ToSocketAddrs;
    use std::os::unix::fs::OpenOptionsExt;
    let texte = std::fs::read_to_string(fichier).map_err(crate::perdu("tunnel", "tunnel-illisible"))?;
    let wireguard = texte.lines().any(|l| l.trim() == "[Interface]");
    let genre = if wireguard { "wireguard" } else { "openvpn" };
    let serveurs = serveurs(&texte, wireguard);
    if serveurs.is_empty() {
        return Err("tunnel-illisible");
    }
    let (mut adresses, mut regles) = (Vec::new(), Vec::new());
    if rien_dehors {
        for (hote, port, proto) in &serveurs {
            let trouvees = (hote.as_str(), *port)
                .to_socket_addrs()
                .map_err(crate::perdu("tunnel, adresse", "tunnel-nom"))?;
            let adresse =
                trouvees.map(|a| a.ip()).min_by_key(std::net::IpAddr::is_ipv6).ok_or("tunnel-nom")?;
            adresses.push((hote.clone(), adresse.to_string()));
            regles.push(regle(&adresse.to_string(), *port, proto));
            if adresse.is_ipv6() {
                // Sans elles, la machine ne trouve plus la box, donc plus le VPN.
                for mot in ["neighbour-solicitation", "neighbour-advertisement"] {
                    regles.push(format!("rule family=\"ipv6\" icmp-type name=\"{mot}\" accept"));
                }
            }
        }
    }
    // Le nom du fichier devient celui de l'interface : quinze signes simples au plus.
    let nom: String = fichier.file_stem().unwrap_or_default().to_string_lossy().to_lowercase();
    let nom: String = nom.chars().filter(|c| c.is_ascii_alphanumeric() || *c == '-').take(15).collect();
    let nom = if nom.is_empty() { "tunnel".to_owned() } else { nom };
    // Le fichier porte une clé privée : la copie est à cette session seule, et ne vit que le temps de l'import.
    let dossier = PathBuf::from(std::env::var_os("XDG_RUNTIME_DIR").ok_or("tunnel-rate")?);
    let copie = dossier.join(format!("{nom}.{}", if wireguard { "conf" } else { "ovpn" }));
    let ecrire = || -> std::io::Result<()> {
        use std::io::Write;
        abib_etat::oter(&copie);
        let mut f = std::fs::OpenOptions::new().write(true).create_new(true).mode(0o600).open(&copie)?;
        f.write_all(avec_adresses(&texte, &adresses).as_bytes())
    };
    ecrire().map_err(crate::perdu("tunnel, copie", "tunnel-rate"))?;
    let avant: Vec<String> = liens().into_iter().map(|l| l.uuid).collect();
    let chemin = copie.to_string_lossy();
    let issue = Outil::Nmcli.faire(&["connection", "import", "type", genre, "file", &chemin]);
    abib_etat::oter(&copie);
    issue.map_err(|e| {
        eprintln!("tunnel : {e}");
        if e.contains("plugin") { "tunnel-module" } else { "tunnel-rate" }
    })?;
    let neuf = liens().into_iter().find(|l| !avant.contains(&l.uuid)).ok_or("tunnel-rate")?;
    let depart = if rien_dehors { "yes" } else { "no" };
    let reglages =
        ["connection", "modify", &neuf.uuid, "connection.zone", TUNNEL, "connection.autoconnect", depart];
    Outil::Nmcli.faire(&reglages).map_err(crate::perdu("tunnel, réglage", "tunnel-rate"))?;
    if rien_dehors {
        bloquer(&regles).map_err(|e| {
            eprintln!("pare-feu : {e}");
            // Un VPN ajouté sans le blocage demandé mentirait : on revient au point de départ.
            crate::noter(
                "tunnel à retirer",
                Outil::Nmcli.faire(&["connection", "delete", "uuid", &neuf.uuid]),
            );
            "strict-rate"
        })?;
    }
    Ok("tunnel-pret")
}

/// Les fichiers de tunnel dans Téléchargements : c'est là que le navigateur les pose.
fn fichiers() -> Vec<PathBuf> {
    let dossier = crate::reprise::arrivee(abib_migration::Genre::Telechargements);
    let entrees = std::fs::read_dir(dossier).into_iter().flatten().flatten().map(|e| e.path());
    let convient = |p: &PathBuf| p.extension().is_some_and(|e| e == "conf" || e == "ovpn");
    let mut fichiers: Vec<PathBuf> = entrees.filter(convient).collect();
    fichiers.sort();
    fichiers.truncate(8);
    fichiers
}

/// Une personne présente tape son mot de passe avant que celui du Wi-Fi s'affiche (RES-012).
fn montrer(lien: &Lien) -> Result<Carte, &'static str> {
    let moi = std::process::id().to_string();
    let accord = Command::new("/usr/bin/pkcheck")
        .args(["--action-id", "sn.abib.reseau.montrer", "--process", &moi, "--allow-user-interaction"])
        .env_clear()
        .status();
    if !accord.is_ok_and(|a| a.success()) {
        return Err("montrer-refuse");
    }
    let quoi = "802-11-wireless.ssid,802-11-wireless-security.psk";
    let lu =
        Outil::Nmcli.lire(&["-s", "-g", quoi, "connection", "show", &lien.uuid]).ok_or("montrer-rate")?;
    let mut lignes = lu.lines().map(|l| champs(l).concat());
    let nom = lignes.next().filter(|n| !n.is_empty()).unwrap_or_else(|| lien.nom.clone());
    Ok(Carte { nom, passe: lignes.next().unwrap_or_default() })
}

/// Douze signes sans jumeaux : on les recopie d'un écran à l'autre.
fn passe_au_hasard() -> Option<String> {
    use std::io::Read;
    const SIGNES: &[u8; 32] = b"abcdefghijkmnpqrstuvwxyz23456789";
    let mut octets = [0_u8; 12];
    std::fs::File::open("/dev/urandom").ok()?.read_exact(&mut octets).ok()?;
    octets.iter().map(|o| SIGNES.get(usize::from(o % 32)).map(|s| char::from(*s))).collect()
}

fn partager(duree: &str) -> Result<Reponse, &'static str> {
    let nom = dire("point-nom");
    let passe = passe_au_hasard().ok_or("point-rate")?;
    let uuid = Services::ouvrir().point_d_acces(&nom, &passe).map_err(|e| {
        eprintln!("point d'accès : {e}");
        "point-rate"
    })?;
    if !duree.is_empty() {
        // L'échéance vit hors de cette fenêtre : la fermer n'oublie pas de couper (RES-011).
        let quand = format!("--on-active={duree}");
        let arret = ["--user", "--collect", "--quiet", "--unit=abib-point-d-acces", &quand, "--"];
        let fin = ["/usr/bin/nmcli", "connection", "down", "uuid", &uuid];
        let pose = Command::new("/usr/bin/systemd-run").args(arret).args(fin).status();
        if !pose.is_ok_and(|p| p.success()) {
            // Sans échéance sûre, on n'ouvre pas : la personne en a demandé une.
            let ferme = Outil::Nmcli.faire(&["connection", "down", "uuid", &uuid]);
            ferme.map_err(crate::perdu("point d'accès", "point-arret-rate"))?;
            return Err("point-rate");
        }
    }
    Ok(Reponse::Point(Some(Carte { nom, passe })))
}

fn travailler(voix: &Dire<Message>, faire: impl FnOnce() -> Result<Reponse, &'static str> + Send + 'static) {
    let voix = voix.clone();
    std::thread::spawn(move || {
        voix.dire(Message::Connexions(faire().unwrap_or_else(|cle| Reponse::Fait(cle, false))));
        voix.dire(Message::Connexions(Reponse::Lus(liens(), blocage())));
    });
}

impl Connexions {
    pub(crate) fn lire(voix: &Dire<Message>) {
        let voix = voix.clone();
        std::thread::spawn(move || voix.dire(Message::Connexions(Reponse::Lus(liens(), blocage()))));
    }

    pub(crate) fn occupe(&self) -> bool {
        self.vue != Vue::Rien
    }

    pub(crate) fn lieu(&self) -> usize {
        self.vue as usize * 2 + usize::from(self.carte.is_some())
    }

    pub(crate) fn annonce(&self) -> &str {
        &self.mot
    }

    fn lien(&self) -> Option<&Lien> {
        self.ici.as_ref().and_then(|i| self.liens.iter().find(|l| l.uuid == *i))
    }

    /// Ouvre la fiche du réseau en cours, depuis la liste des Wi-Fi.
    pub(crate) fn ouvrir(&mut self, nom: &str) -> bool {
        self.montre.changer();
        self.carte = None;
        self.ici = self.liens.iter().find(|l| l.actif && l.nom == nom).map(|l| l.uuid.clone());
        if self.ici.is_some() {
            self.vue = Vue::Fiche;
        }
        self.ici.is_some()
    }

    fn mot(&self, page: &mut Page<Quoi>) {
        if !self.mot.is_empty() {
            if self.rate { page.erreur(&self.mot) } else { page.note(&self.mot) }
        }
    }

    /// Sous la liste des Wi-Fi.
    pub(crate) fn liste(&self, page: &mut Page<Quoi>) {
        let t = textes();
        for l in self.liens.iter().filter(|l| l.actif && !l.tunnel() && !l.sans_fil()) {
            let genre = dire(if l.genre == "gsm" { "lien-mobile" } else { "lien-cable" });
            page.rangee(&l.nom, &genre, &dire("relie"), true, Some(Quoi::Fiche(l.uuid.clone())));
        }
        self.mot(page);
        page.section(&dire("tunnels"));
        page.note(&dire("tunnels-dit"));
        for l in self.liens.iter().filter(|l| l.tunnel()) {
            let mot = dire(if l.actif { "ouvert" } else { "ferme" });
            page.ligne(Ligne::nouvelle(
                l.nom.clone(),
                Controle::Bascule(l.actif, mot),
                Quoi::Tunnel(l.uuid.clone()),
            ));
            let mot = t.dire("tunnel-retirer", &[("nom", l.nom.clone().into())]);
            page.boutons([(mot, Bouton::Lien, Quoi::Retirer(l.uuid.clone()))]);
        }
        if self.strict != Blocage::Leve {
            match self.strict {
                Blocage::Douteux => page.erreur(&dire("strict-doute")),
                _ => page.texte(&dire("strict-pose")),
            }
            page.boutons([(dire("strict-liberer"), Bouton::Simple, Quoi::Liberer)]);
        }
        page.boutons([(dire("tunnel-importer"), Bouton::Simple, Quoi::Importer)]);
        page.section(&dire("point"));
        match &self.point {
            Some(carte) => {
                if abib_widgets::regarde() {
                    page.texte(&dire("carre-masque"));
                } else {
                    page.texte(&t.dire(
                        "point-ouvert",
                        &[("nom", carte.nom.clone().into()), ("passe", carte.passe.clone().into())],
                    ));
                    montrer_le_carre(page, carte);
                }
                page.boutons([(dire("point-arreter"), Bouton::Simple, Quoi::Arreter)]);
            }
            None => {
                page.note(&dire("point-dit"));
                page.boutons([(dire("point-ouvrir"), Bouton::Simple, Quoi::Partager)]);
            }
        }
    }

    pub(crate) fn page(&self, page: &mut Page<Quoi>) {
        let retour = || (dire("retour"), Bouton::Lien, Quoi::Retour);
        match self.vue {
            Vue::Rien => {}
            Vue::Fiche => {
                let Some(l) = self.lien() else { return };
                page.tete(&l.nom, &dire("relie"));
                self.mot(page);
                if self.carte.is_some() && abib_widgets::regarde() {
                    page.texte(&dire("carre-masque"));
                } else if let Some(carte) = &self.carte {
                    page.texte(&dire("carre-dit"));
                    montrer_le_carre(page, carte);
                    if !carte.passe.is_empty() {
                        page.section(&dire("passe"));
                        page.texte(&carte.passe);
                    }
                    return page.boutons([retour()]);
                }
                let confiance = l.zone == CONFIANCE;
                let mut ligne = Ligne::nouvelle(
                    dire("confiance"),
                    Controle::Bascule(confiance, dire(if confiance { "oui" } else { "non" })),
                    Quoi::Confiance,
                );
                ligne.detail = dire("confiance-dit");
                page.ligne(ligne);
                let noms = NOMS.iter().map(|(cle, _)| dire(cle)).collect();
                let mut ligne = Ligne::nouvelle(
                    dire("dns"),
                    Controle::Choix(noms, Some(rang_des_noms(&l.noms))),
                    Quoi::Noms,
                );
                ligne.detail = dire("dns-dit");
                page.ligne(ligne);
                page.espace(8.0);
                if l.sans_fil() {
                    page.boutons([
                        (dire("montrer"), Bouton::Simple, Quoi::Montrer),
                        (dire("oublier"), Bouton::Simple, Quoi::Oublier),
                        retour(),
                    ]);
                } else {
                    page.boutons([retour()]);
                }
            }
            Vue::Importer => {
                page.tete(&dire("tunnel-titre"), &dire("tunnel-sous"));
                self.mot(page);
                let oui = self.strict_en_cours;
                let mut ligne = Ligne::nouvelle(
                    dire("strict"),
                    Controle::Bascule(oui, dire(if oui { "oui" } else { "non" })),
                    Quoi::Strict,
                );
                ligne.detail = dire("strict-dit");
                page.ligne(ligne);
                page.section(&dire("tunnel-fichiers"));
                let fichiers = fichiers();
                if fichiers.is_empty() {
                    page.note(&dire("tunnel-aucun"));
                }
                for f in fichiers {
                    let nom = f.file_name().unwrap_or_default().to_string_lossy().into_owned();
                    page.rangee(&nom, "", "", false, Some(Quoi::Fichier(f)));
                }
                if self.attend {
                    page.progres(None, &dire("attente"));
                }
                page.espace(8.0);
                page.boutons([retour()]);
            }
            Vue::Partager => {
                page.tete(&dire("point"), &dire("point-sous"));
                self.mot(page);
                page.texte(&dire("point-prevenir"));
                let noms = DUREES.iter().map(|(cle, _)| dire(cle)).collect();
                page.ligne(Ligne::nouvelle(
                    dire("point-duree"),
                    Controle::Choix(noms, Some(self.duree)),
                    Quoi::Duree,
                ));
                if self.attend {
                    page.progres(None, &dire("attente"));
                }
                page.espace(8.0);
                page.boutons([(dire("point-ouvrir"), Bouton::Principal, Quoi::Partager), retour()]);
            }
        }
    }

    fn regler(&mut self, voix: &Dire<Message>, valeurs: Vec<String>) {
        let Some(uuid) = self.ici.clone() else { return };
        self.attend = true;
        travailler(voix, move || {
            let mut mots = vec!["connection", "modify", &uuid];
            mots.extend(valeurs.iter().map(String::as_str));
            Outil::Nmcli.faire(&mots).map_err(crate::perdu("lien", "lien-rate"))?;
            // Le réglage prend effet sur le lien ouvert, sans le couper.
            let carte = Outil::Nmcli.lire(&["-g", "GENERAL.DEVICES", "connection", "show", &uuid]);
            let carte = carte.unwrap_or_default();
            if !carte.is_empty() && Outil::Nmcli.faire(&["device", "reapply", &carte]).is_err() {
                Outil::Nmcli
                    .faire(&["connection", "up", "uuid", &uuid])
                    .map_err(crate::perdu("lien", "lien-rate"))?;
            }
            Ok(Reponse::Fait("lien-regle", true))
        });
    }

    pub(crate) fn geste(&mut self, quoi: Quoi, geste: &Geste, voix: &Dire<Message>) -> Suite<Quoi> {
        self.mot.clear();
        match (quoi, geste) {
            (Quoi::Noms, Geste::Choisir(i)) => {
                let Some((_, adresses)) = NOMS.get(*i) else { return Suite::Rien };
                let (quatre, six): (Vec<&str>, Vec<&str>) =
                    adresses.split(' ').filter(|a| !a.is_empty()).partition(|a| !a.contains("::"));
                let choisi = !adresses.is_empty();
                let oui = if choisi { "yes" } else { "no" };
                let paires = [
                    ("ipv4.dns", quatre.join(" ")),
                    ("ipv6.dns", six.join(" ")),
                    ("ipv4.ignore-auto-dns", oui.into()),
                    ("ipv6.ignore-auto-dns", oui.into()),
                    ("connection.dns-over-tls", if choisi { "yes".into() } else { "default".to_owned() }),
                ];
                self.regler(voix, paires.into_iter().flat_map(|(cle, v)| [cle.to_owned(), v]).collect());
            }
            (Quoi::Duree, Geste::Choisir(i)) => self.duree = *i,
            (quoi, Geste::Toucher) => return self.toucher(quoi, voix),
            _ => {}
        }
        Suite::Rien
    }

    fn toucher(&mut self, quoi: Quoi, voix: &Dire<Message>) -> Suite<Quoi> {
        match quoi {
            Quoi::Fiche(uuid) => {
                self.ici = Some(uuid);
                self.vue = Vue::Fiche;
                return Suite::Tenir(Quoi::Confiance);
            }
            Quoi::Retour => {
                // Le mot de passe quitte la mémoire de la fenêtre avec la page.
                self.montre.changer();
                self.vue = if self.carte.take().is_some() { Vue::Fiche } else { Vue::Rien };
            }
            Quoi::Confiance => {
                let zone = self.lien().map_or("", |l| if l.zone == CONFIANCE { "" } else { CONFIANCE });
                self.regler(voix, vec!["connection.zone".into(), zone.into()]);
            }
            Quoi::Montrer => {
                if let Some(lien) = self.lien().cloned() {
                    let jeton = self.montre.changer();
                    travailler(voix, move || montrer(&lien).map(|c| Reponse::Carte(jeton, c)));
                }
            }
            Quoi::Oublier => {
                if let Some(uuid) = self.ici.take() {
                    self.vue = Vue::Rien;
                    travailler(voix, move || {
                        Outil::Nmcli
                            .faire(&["connection", "delete", "uuid", &uuid])
                            .map_err(crate::perdu("lien", "lien-rate"))?;
                        Ok(Reponse::Fait("oublie", true))
                    });
                }
            }
            Quoi::Retirer(uuid) => {
                travailler(voix, move || {
                    Outil::Nmcli
                        .faire(&["connection", "delete", "uuid", &uuid])
                        .map_err(crate::perdu("tunnel retiré", "lien-rate"))?;
                    Ok(Reponse::Fait("tunnel-retire", true))
                });
                return Suite::Tenir(Quoi::Importer);
            }
            Quoi::Tunnel(uuid) => {
                let ouvrir = self.liens.iter().find(|l| l.uuid == uuid).is_some_and(|l| !l.actif);
                travailler(voix, move || {
                    let quoi = if ouvrir { "up" } else { "down" };
                    let issue = Outil::Nmcli.faire(&["--wait", "30", "connection", quoi, "uuid", &uuid]);
                    issue.map_err(crate::perdu("tunnel", "tunnel-muet"))?;
                    Ok(Reponse::Fait(if ouvrir { "tunnel-ouvert" } else { "tunnel-ferme" }, true))
                });
            }
            Quoi::Importer => {
                self.vue = Vue::Importer;
                return Suite::Tenir(Quoi::Strict);
            }
            Quoi::Strict => self.strict_en_cours = !self.strict_en_cours,
            Quoi::Fichier(fichier) if !self.attend => {
                self.attend = true;
                let rien_dehors = self.strict_en_cours;
                travailler(voix, move || importer(&fichier, rien_dehors).map(|cle| Reponse::Fait(cle, true)));
            }
            Quoi::Liberer => travailler(voix, || {
                liberer().map_err(crate::perdu("blocage levé", "strict-rate"))?;
                Ok(Reponse::Fait("strict-leve", true))
            }),
            Quoi::Partager if self.vue == Vue::Partager => {
                if !self.attend {
                    self.attend = true;
                    let duree = DUREES.get(self.duree).map_or("", |(_, d)| d);
                    travailler(voix, move || partager(duree));
                }
            }
            Quoi::Partager => {
                self.vue = Vue::Partager;
                return Suite::Tenir(Quoi::Duree);
            }
            Quoi::Arreter => {
                if let Some(carte) = self.point.clone() {
                    travailler(voix, move || {
                        Outil::Nmcli
                            .faire(&["connection", "down", "id", &carte.nom])
                            .map_err(crate::perdu("point d'accès", "point-arret-rate"))?;
                        #[expect(
                            clippy::let_underscore_must_use,
                            reason = "l'échéance fermera un partage déjà fermé"
                        )]
                        let _ = Outil::Systemctl.faire(&["--user", "stop", "abib-point-d-acces.timer"]);
                        Ok(Reponse::Point(None))
                    });
                }
            }
            Quoi::Noms | Quoi::Duree | Quoi::Fichier(_) => {}
        }
        Suite::Rien
    }

    pub(crate) fn recevoir(&mut self, reponse: Reponse) -> Suite<Quoi> {
        match reponse {
            Reponse::Lus(liens, strict) => {
                self.attend = false;
                // L'échéance a pu couper le partage pendant que la fenêtre était ouverte.
                let ouvert = |c: &Carte| liens.iter().any(|l| l.nom == c.nom && l.actif);
                self.point = self.point.take().filter(ouvert);
                (self.liens, self.strict) = (liens, strict);
            }
            Reponse::Carte(jeton, _) if jeton != self.montre => {}
            Reponse::Carte(_, carte) => {
                self.carte = Some(carte);
                return Suite::Tenir(Quoi::Retour);
            }
            Reponse::Point(carte) => {
                self.vue = Vue::Rien;
                self.point = carte;
                let quoi = if self.point.is_some() { Quoi::Arreter } else { Quoi::Partager };
                return Suite::Tenir(quoi);
            }
            Reponse::Fait(cle, bien) => {
                self.attend = false;
                self.mot = dire(cle);
                self.rate = !bien;
                if bien && self.vue == Vue::Importer {
                    self.vue = Vue::Rien;
                    return Suite::Tenir(Quoi::Importer);
                }
            }
        }
        Suite::Rien
    }
}

fn montrer_le_carre(page: &mut Page<Quoi>, carte: &Carte) {
    if let Some((cote, cases)) = carre(&texte_du_carre(carte)) {
        page.damier(cote, cases, &textes().dire("carre", &[("nom", carte.nom.clone().into())]));
    }
}

fn rang_des_noms(noms: &str) -> usize {
    let premier = noms.split([',', ' ']).next().unwrap_or_default();
    if premier.is_empty() {
        return 0;
    }
    NOMS.iter().skip(1).position(|(_, a)| a.starts_with(premier)).map_or(0, |i| i + 1)
}

#[cfg(test)]
mod essais {
    use super::*;

    #[test]
    fn le_carre_protege_les_signes_du_mot_de_passe() {
        let carte = Carte { nom: "Chez; moi".into(), passe: "a:b\\c".into() };
        assert_eq!(texte_du_carre(&carte), "WIFI:T:WPA;S:Chez\\; moi;P:a\\:b\\\\c;;");
        let (cote, cases) = carre(&texte_du_carre(&carte)).unwrap();
        assert_eq!(cases.len(), cote * cote);
        assert!(cases[0] && cases[6] && !cases[7], "le repère du coin");
    }

    #[test]
    fn les_serveurs_d_un_tunnel_se_lisent_et_deviennent_des_adresses() {
        let wg = "[Interface]\nPrivateKey = x\n[Peer]\nEndpoint = vpn.exemple.org:51820\n";
        assert_eq!(serveurs(wg, true), [("vpn.exemple.org".into(), 51820, "udp")]);
        let v6 = avec_adresses(wg, &[("vpn.exemple.org".into(), "2001:db8::1".into())]);
        assert!(v6.contains("Endpoint = [2001:db8::1]:51820"), "{v6}");
        let ovpn = "client\nproto tcp\nremote a.exemple.org 443\nremote b.exemple.org 1194 udp\n";
        assert_eq!(
            serveurs(ovpn, false),
            [("a.exemple.org".into(), 443, "tcp"), ("b.exemple.org".into(), 1194, "udp")]
        );
        assert!(regle("2001:db8::1", 1, "udp").contains("family=\"ipv6\""));
    }

    #[test]
    fn un_blocage_regle_mais_pas_applique_ne_se_dit_pas_actif() {
        let dit = |tete: &str, cible: &str, regles: &str| {
            let texte = format!("{tete}\n  priority: -1\n  target: {cible}\n  rich rules: \n{regles}");
            lire_la_politique(&texte)
        };
        let regle = "\trule family=\"ipv4\" destination address=\"1.2.3.4\" accept";
        let bloque = dit("abib-strict (active)", "DROP", regle);
        let ouvre = dit("abib-strict (active)", "CONTINUE", "");
        assert_eq!(juger(bloque.as_ref(), bloque.as_ref()), Blocage::Pose);
        assert_eq!(juger(ouvre.as_ref(), bloque.as_ref()), Blocage::Douteux, "rechargement refusé");
        assert_eq!(juger(None, bloque.as_ref()), Blocage::Douteux, "pare-feu arrêté");
        assert_eq!(juger(bloque.as_ref(), dit("abib-strict", "DROP", "").as_ref()), Blocage::Douteux);
        let debranche = dit("abib-strict (active, disabled)", "DROP", regle);
        assert_eq!(juger(debranche.as_ref(), bloque.as_ref()), Blocage::Douteux);
        assert_eq!(juger(ouvre.as_ref(), ouvre.as_ref()), Blocage::Leve);
    }

    #[test]
    fn le_mot_de_passe_d_un_reseau_ne_se_montre_pas_sur_un_autre() {
        let mut page = Connexions::default();
        let carte = || Carte { nom: "A".into(), passe: "secret".into() };
        let lien = |uuid: &str| Lien { uuid: uuid.into(), nom: uuid.into(), actif: true, ..Lien::default() };
        page.liens = vec![lien("a"), lien("b")];
        page.ouvrir("a");
        let demande = page.montre.changer();
        page.toucher(Quoi::Retour, &Dire::nouvelle(drop));
        page.ouvrir("b");
        page.recevoir(Reponse::Carte(demande, carte()));
        assert!(page.carte.is_none());
        let demande = page.montre.changer();
        page.recevoir(Reponse::Carte(demande, carte()));
        assert!(page.carte.is_some());
    }

    #[test]
    fn le_fournisseur_de_noms_se_reconnait() {
        assert_eq!(rang_des_noms(""), 0);
        assert_eq!(rang_des_noms("9.9.9.9#dns.quad9.net"), 1);
        assert_eq!(rang_des_noms("192.168.1.1"), 0);
    }

    #[test]
    fn un_mot_de_passe_de_partage_est_long_et_change() {
        let (a, b) = (passe_au_hasard().unwrap(), passe_au_hasard().unwrap());
        assert!(a.len() == 12 && a != b);
    }
}

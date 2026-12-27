// SPDX-License-Identifier: GPL-3.0-or-later
//! Garde la liste de confiance et l'état des versions hors de la version, les rafraîchit, et règle la politique que
//! bootc applique (PUB-011, ADR-059). La vérification est celle d'OpenSSL.
use std::os::unix::fs::DirBuilderExt;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

use serde::{Deserialize, Serialize};
use serde_json::{Map, Value, json};

use crate::confiance::{self, Enveloppe, Etat, Liste, Refus};
use crate::journal;

/// Dans l'image : les clés racines, la première liste, et où trouver les suivantes.
const FICHES: &str = "/usr/share/abib/confiance";
/// Hors de l'image : un retour arrière ne le ramène pas.
const GARDE: &str = "/var/lib/abib/confiance.json";
/// Le numéro de la dernière liste, à part : une liste abîmée ne fait pas oublier ce qu'elle révoquait.
const NUMERO: &str = "confiance-numero.json";
const CLES: &str = "/var/lib/abib/cles";
const TEXTES: [&str; 2] = ["liste.json", "versions.json"];
const POLITIQUE: &str = "/etc/containers/policy.json";
/// Le système porté par la clé d'installation. Le chemin réel : la politique ne suit pas les liens (ADR-063).
const SUR_LA_CLE: &str = "/run/initramfs/live/abib";

#[derive(Debug, Default, Serialize, Deserialize)]
struct Garde {
    schema: u32,
    liste: Option<Enveloppe>,
    versions: Option<Enveloppe>,
    /// Depuis quand on attend un premier état signé. Ensuite, c'est la date de l'état qui compte.
    attente: i64,
    #[serde(flatten)]
    autres: Map<String, Value>,
}

#[derive(Debug, Deserialize)]
struct Source {
    depot: String,
    adresse: String,
}

#[derive(Debug)]
pub(crate) struct Gardien {
    garde: Garde,
    racines: Vec<String>,
    source: Source,
    liste: Option<Liste>,
    versions: Option<Etat>,
    lieu: Lieu,
    fiches: PathBuf,
    /// Ce que l'on gardait a été relu. Sinon rien ne s'écrit : on effacerait la mémoire des vieux numéros.
    relue: bool,
    /// La plus haute liste jamais adoptée ici.
    dernier: u64,
    /// La politique sur le disque est bien celle de la liste.
    appliquee: bool,
}

#[derive(Debug)]
struct Lieu {
    garde: PathBuf,
    cles: PathBuf,
    politique: PathBuf,
}

/// OpenSSL lit des fichiers. Leur dossier est à nous seuls et disparaît aussitôt.
fn verifier(cle: &str, texte: &[u8], signature: &[u8]) -> Result<bool, Refus> {
    let mut hasard = [0_u8; 8];
    if rustix::rand::getrandom(&mut hasard, rustix::rand::GetRandomFlags::empty()).is_err() {
        return Err(Refus::Panne);
    }
    let ici = std::env::temp_dir().join(format!("abib-confiance-{:x}", u64::from_le_bytes(hasard)));
    if std::fs::DirBuilder::new().mode(0o700).create(&ici).is_err() {
        return Err(Refus::Panne);
    }
    let poser = |nom: &str, octets: &[u8]| {
        let chemin = ici.join(nom);
        std::fs::write(&chemin, octets).ok().map(|()| chemin)
    };
    let bon = (|| {
        let (cle, texte, signature) =
            (poser("cle", cle.as_bytes())?, poser("texte", texte)?, poser("signature", signature)?);
        let mut openssl = Command::new("/usr/bin/openssl");
        openssl.args(["pkeyutl", "-verify", "-pubin", "-rawin", "-inkey"]).arg(cle);
        openssl.arg("-in").arg(texte).arg("-sigfile").arg(signature);
        openssl.stdin(Stdio::null()).stdout(Stdio::null()).stderr(Stdio::null());
        // Tué, ou jamais lancé : il n'a rien dit de la signature.
        openssl.status().ok()?.code().map(|c| c == 0)
    })();
    let _ = std::fs::remove_dir_all(ici);
    bon.ok_or(Refus::Panne)
}

/// Rien n'est envoyé, sinon l'adresse IP et la date, comme pour toute page.
pub(crate) fn telecharger(adresse: &str) -> Option<Enveloppe> {
    let sortie = Command::new("/usr/bin/curl")
        .env_clear()
        .args([
            "--disable",
            "--silent",
            "--fail",
            "--location",
            "--proto",
            "=https",
            "--proto-redir",
            "=https",
        ])
        .args(["--max-time", "30", "--max-filesize", "100000", "--user-agent", "abib", adresse])
        .stdin(Stdio::null())
        .stderr(Stdio::null())
        .output()
        .ok()?;
    serde_json::from_slice(&sortie.stdout).ok().filter(|_| sortie.status.success())
}

pub(crate) fn reseau_marche() -> bool {
    let nmcli = Command::new("/usr/bin/nmcli").args(["networking", "connectivity"]).output();
    nmcli.is_ok_and(|s| s.stdout.trim_ascii() == b"full")
}

/// Tout est refusé, sauf notre dépôt signé par une clé en cours. `cle` : aussi le système porté par la clé.
fn politique(depot: &str, chemins: &[PathBuf], cle: bool) -> Value {
    let regle = |identite: Value| {
        if chemins.is_empty() {
            json!([{"type": "reject"}])
        } else {
            json!([{"type": "sigstoreSigned", "keyPaths": chemins, "signedIdentity": identite}])
        }
    };
    let mut transports = Map::new();
    let docker = Map::from_iter([(depot.to_owned(), regle(json!({"type": "matchRepository"})))]);
    transports.insert("docker".into(), docker.into());
    if cle {
        // Dans un dossier, la signature porte toujours le nom du dépôt.
        let identite = json!({"type": "exactRepository", "dockerRepository": depot});
        transports.insert("dir".into(), json!({SUR_LA_CLE: regle(identite)}));
    }
    json!({"default": [{"type": "reject"}], "transports": transports})
}

impl Gardien {
    /// Sur la clé, avant d'installer : accepter le système qu'elle porte, s'il est signé (PUB-001). Rend faux si
    /// l'image n'a aucune clé racine. La liste y vaut sans limite de date : une vieille clé doit pouvoir installer
    /// sans réseau (C2). Le système posé relira la liste avant sa première mise à jour (ADR-063).
    pub(crate) fn regler_la_cle() -> std::io::Result<bool> {
        let lieu = Lieu { garde: GARDE.into(), cles: CLES.into(), politique: POLITIQUE.into() };
        Self::regler_la_cle_dans(Path::new(FICHES), lieu)
    }

    fn regler_la_cle_dans(fiches: &Path, lieu: Lieu) -> std::io::Result<bool> {
        // L'heure est au plus tôt celle de la liste : partir de zéro, c'est la prendre le jour de sa signature.
        let Some(gardien) = Self::ouvrir_dans(fiches, lieu, 0) else { return Ok(false) };
        let chemins = gardien.poser_cles(0)?;
        let texte = politique(&gardien.source.depot, &chemins, true);
        abib_etat::garder(&gardien.lieu.politique, &texte)?;
        // Mieux vaut échouer ici, avant la marque de la clé saine, qu'après avoir partitionné un disque.
        if chemins.is_empty() {
            return Err(std::io::Error::other("aucune clé d'image dans la liste signée"));
        }
        Ok(true)
    }

    fn poser_cles(&self, horloge: i64) -> std::io::Result<Vec<PathBuf>> {
        let cles = self.liste.as_ref().map(|l| l.images(self.heure(horloge))).unwrap_or_default();
        let mut chemins = Vec::new();
        for (i, cle) in cles.iter().enumerate() {
            let chemin = self.lieu.cles.join(format!("{i}.pub"));
            abib_etat::ecrire(&chemin, cle.pem.as_bytes())?;
            chemins.push(chemin);
        }
        Ok(chemins)
    }

    /// `None` tant que l'image ne porte aucune clé racine : la politique livrée refuse alors toute version (PUB-001).
    pub(crate) fn ouvrir(maintenant: i64) -> Option<Self> {
        let lieu = Lieu { garde: GARDE.into(), cles: CLES.into(), politique: POLITIQUE.into() };
        Self::ouvrir_dans(Path::new(FICHES), lieu, maintenant)
    }

    fn ouvrir_dans(fiches: &Path, lieu: Lieu, maintenant: i64) -> Option<Self> {
        let racines: Vec<String> = std::fs::read_dir(fiches.join("racines"))
            .into_iter()
            .flatten()
            .filter_map(|e| std::fs::read_to_string(e.ok()?.path()).ok())
            .collect();
        if racines.is_empty() {
            return None;
        }
        let source = abib_etat::lire(&fiches.join("source.json")).ok()??;
        let mut gardien = Self {
            racines,
            source,
            liste: None,
            versions: None,
            lieu,
            fiches: fiches.to_path_buf(),
            relue: false,
            dernier: 0,
            appliquee: false,
            garde: Garde::default(),
        };
        gardien.relire(maintenant);
        gardien.appliquer(maintenant);
        Some(gardien)
    }

    /// Reprend ce que l'on gardait, puis la liste de l'image. Une panne n'est pas un refus : on réessaie plus tard.
    fn relire(&mut self, maintenant: i64) {
        let issue = self.reprendre(maintenant);
        self.relue = issue.is_ok();
        if let Err(e) = issue {
            (self.liste, self.versions, self.garde) = (None, None, Garde::default());
            journal(&format!("confiance gardée non relue : {e}"));
        }
    }

    fn reprendre(&mut self, maintenant: i64) -> Result<(), String> {
        let numero = self.lieu.garde.with_file_name(NUMERO);
        let mut dernier: Option<u64> = match abib_etat::lire(&numero) {
            Ok(n) => n,
            Err(e) if e.kind() == std::io::ErrorKind::Other => None,
            Err(e) => return Err(e.to_string()),
        };
        let mut abimee = false;
        let garde: Garde = match abib_etat::lire(&self.lieu.garde) {
            Ok(garde) => garde.unwrap_or_default(),
            // Le texte est abîmé, et le restera : on le met de côté sans le perdre, et l'image dit la suite.
            Err(e) if e.kind() == std::io::ErrorKind::Other => {
                journal(&format!("confiance gardée abîmée, mise de côté : {e}"));
                std::fs::rename(&self.lieu.garde, self.lieu.garde.with_extension("abime"))
                    .map_err(|e| e.to_string())?;
                abimee = true;
                Garde::default()
            }
            Err(e) => return Err(e.to_string()),
        };
        // Déjà abîmée une fois, et le numéro inconnu : la liste de l'image peut être plus vieille que la révocation.
        // Seule une liste venue du serveur rouvre alors la machine.
        let doute = garde.liste.is_none()
            && dernier.is_none()
            && (abimee || self.lieu.garde.with_extension("abime").exists());
        self.dernier = dernier.take().unwrap_or(0);
        let attente = if garde.attente == 0 { maintenant } else { garde.attente };
        self.garde = Garde { liste: None, versions: None, attente, ..garde };
        // Ce que l'on a gardé se revérifie : les racines de cette version peuvent ne plus être les mêmes.
        let de_l_image = abib_etat::lire(&self.fiches.join("liste.json")).ok().flatten().filter(|_| !doute);
        for liste in [garde.liste, de_l_image].into_iter().flatten() {
            if self.adopter_liste(liste) == Err(Refus::Panne) {
                return Err("vérification impossible".into());
            }
        }
        match garde.versions.map(|v| self.adopter_versions(v)) {
            Some(Err(Refus::Panne)) => Err("vérification impossible".into()),
            _ => Ok(()),
        }
    }

    fn adopter_liste(&mut self, neuve: Enveloppe) -> Result<(), Refus> {
        let gardee = self.liste.as_ref().map(|l| l.numero).zip(self.garde.liste.as_ref());
        let liste = confiance::liste(&neuve, &self.racines, gardee, &verifier)?;
        if liste.numero < self.dernier {
            return Err(Refus::Recul(liste.numero));
        }
        // Une clé d'état retirée emporte ce qu'elle a signé, son numéro compris. Une panne ne retire rien.
        if let Some(versions) = &self.garde.versions {
            match liste.etat(versions, None, &verifier) {
                Ok(_) => {}
                Err(Refus::Panne) => return Err(Refus::Panne),
                Err(_) => {
                    (self.versions, self.garde.versions) = (None, None);
                    self.garde.attente = liste.date();
                }
            }
        }
        self.dernier = liste.numero;
        self.liste = Some(liste);
        self.garde.liste = Some(neuve);
        Ok(())
    }

    fn adopter_versions(&mut self, neuf: Enveloppe) -> Result<(), Refus> {
        let garde = self.versions.as_ref().map(|e| e.numero).zip(self.garde.versions.as_ref());
        let etat = self.liste.as_ref().ok_or(Refus::Signature)?.etat(&neuf, garde, &verifier)?;
        self.versions = Some(etat);
        self.garde.versions = Some(neuf);
        Ok(())
    }

    /// Une date signée borne l'horloge par le bas : elle ne peut pas être dans le futur.
    fn heure(&self, horloge: i64) -> i64 {
        let signees = [self.liste.as_ref().map(Liste::date), self.versions.as_ref().map(Etat::date)];
        signees.into_iter().flatten().fold(horloge, i64::max)
    }

    /// Où lire la liste, puis l'état. Le service les demande sans tenir personne.
    pub(crate) fn adresses(&self) -> [String; 2] {
        TEXTES.map(|nom| format!("{}{nom}", self.source.adresse))
    }

    /// Reçoit les deux textes, avant toute image. Rend vrai si le serveur a répondu.
    pub(crate) fn recevoir(&mut self, horloge: i64, recus: [Option<Enveloppe>; 2]) -> bool {
        if !self.relue {
            self.relire(horloge);
        }
        let mut repondu = false;
        for (nom, recu) in TEXTES.into_iter().zip(recus) {
            let Some(neuf) = recu else { continue };
            repondu = true;
            if !self.relue {
                continue;
            }
            let issue =
                if nom == "liste.json" { self.adopter_liste(neuf) } else { self.adopter_versions(neuf) };
            // Un refus ne change rien à ce que l'on garde. PUB-S2 demande le numéro reçu dans le journal.
            if let Err(e) = issue {
                journal(&format!("{nom} refusé : {e:?}"));
            }
        }
        self.appliquer(horloge);
        repondu
    }

    /// La version du registre est-elle celle que l'état signé annonce ?
    pub(crate) fn juger(&self, machine: &crate::domaine::Machine) -> Result<(), Refus> {
        self.versions.as_ref().ok_or(Refus::Ecart)?.admettre(machine)
    }

    /// Sans liste valable, on ne demande même pas au registre.
    pub(crate) fn valable(&self, horloge: i64) -> Result<(), Refus> {
        if !self.relue || !self.appliquee {
            return Err(Refus::Panne);
        }
        let liste = self.liste.as_ref().ok_or(Refus::Signature)?;
        if liste.perimee(self.heure(horloge)) { Err(Refus::Perimee) } else { Ok(()) }
    }

    pub(crate) fn retenue(&self, horloge: i64, reseau: bool) -> bool {
        let frais = self.versions.as_ref().map_or(self.garde.attente, Etat::date);
        confiance::retenue(frais, self.heure(horloge), reseau)
    }

    /// Garde, puis écrit la politique. Une clé sortie de la liste ne signe plus rien, même appelée à la main.
    pub(crate) fn appliquer(&mut self, horloge: i64) {
        if !self.relue {
            return;
        }
        let poser = || -> std::io::Result<()> {
            let chemins = self.poser_cles(horloge)?;
            let politique = politique(&self.source.depot, &chemins, false);
            // Le numéro d'abord : coupé ou disque plein ensuite, une ancienne liste ne reprend plus la place. Puis la
            // liste, puis la politique, même si la liste n'a pas pu s'écrire : une révocation connue s'applique.
            if self.liste.is_some() {
                abib_etat::garder(&self.lieu.garde.with_file_name(NUMERO), &self.dernier)?;
            }
            let gardee = abib_etat::garder(&self.lieu.garde, &self.garde);
            abib_etat::garder(&self.lieu.politique, &politique).and(gardee)
        };
        let issue = poser();
        // L'ancienne politique accepte peut-être une clé révoquée : tant qu'elle reste, rien ne se prépare.
        self.appliquee = issue.is_ok();
        if let Err(e) = issue {
            journal(&format!("politique non écrite : {e}"));
        }
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::indexing_slicing, clippy::print_stderr, reason = "essai")]
pub(crate) mod essais {
    use super::*;
    use crate::domaine::{JOUR, Machine, Version};

    /// Des clés créées ici, pour cet essai, et effacées avec lui. Le signataire est l'outil du fondateur.
    pub(crate) struct Banc(PathBuf);

    impl Banc {
        pub(crate) fn neuf(nom: &str) -> Self {
            let ici = std::env::temp_dir().join(format!("abib-banc-{nom}-{}", std::process::id()));
            std::fs::create_dir_all(ici.join("fiches/racines")).unwrap();
            let banc = Self(ici);
            for cle in ["racine-1", "racine-2", "vieille", "neuve", "etat", "etrangere"] {
                banc.openssl(&[
                    "genpkey",
                    "-algorithm",
                    "ed25519",
                    "-out",
                    &banc.chemin(&format!("{cle}.essai")),
                ]);
                let (prive, public) =
                    (banc.chemin(&format!("{cle}.essai")), banc.chemin(&format!("{cle}.pub")));
                banc.openssl(&["pkey", "-in", &prive, "-pubout", "-out", &public]);
            }
            for r in ["racine-1.pub", "racine-2.pub"] {
                std::fs::copy(banc.0.join(r), banc.0.join("fiches/racines").join(r)).unwrap();
            }
            let source = r#"{"depot":"exemple.invalid/abib","adresse":""}"#;
            std::fs::write(banc.0.join("fiches/source.json"), source).unwrap();
            banc
        }

        fn chemin(&self, nom: &str) -> String {
            self.0.join(nom).to_str().unwrap().to_owned()
        }

        fn openssl(&self, mots: &[&str]) {
            assert!(
                Command::new("/usr/bin/openssl").args(mots).output().unwrap().status.success(),
                "{:?}",
                self.0
            );
        }

        fn outil(&self, mots: &[&str]) -> Vec<u8> {
            let outil = concat!(env!("CARGO_MANIFEST_DIR"), "/../../outils/confiance.py");
            let s = Command::new("/usr/bin/env").arg("python3").arg(outil).args(mots).output().unwrap();
            assert!(s.status.success(), "{}{:?}", String::from_utf8_lossy(&s.stderr), self.0);
            s.stdout
        }

        fn signer(&self, texte: &[u8], nom: &str, cles: &[&str]) -> Enveloppe {
            let fichier = self.chemin(nom);
            std::fs::write(&fichier, texte).unwrap();
            for cle in cles {
                self.outil(&["signer", &fichier, cle, &self.chemin(&format!("{cle}.essai"))]);
            }
            serde_json::from_slice(&std::fs::read(&fichier).unwrap()).unwrap()
        }

        pub(crate) fn liste(&self, numero: &str, date: &str, image: &str, signe: &[&str]) -> Enveloppe {
            let (image, etat) = (self.chemin(&format!("{image}.pub")), self.chemin("etat.pub"));
            let mots = [
                "liste",
                numero,
                date,
                "180",
                &format!("image:stable:{image}"),
                &format!("etat:etat:{etat}"),
            ];
            self.signer(&self.outil(&mots), "liste.json", signe)
        }

        pub(crate) fn versions(&self, numero: &str, date: &str, version: &str) -> Enveloppe {
            let texte =
                self.outil(&["versions", numero, date, &format!("stable={version}@sha256:{version}")]);
            self.signer(&texte, "versions.json", &["etat"])
        }

        pub(crate) fn gardien(&self, maintenant: i64) -> Gardien {
            let lieu = Lieu {
                garde: self.0.join("var/confiance.json"),
                cles: self.0.join("var/cles"),
                politique: self.0.join("etc/policy.json"),
            };
            Gardien::ouvrir_dans(&self.0.join("fiches"), lieu, maintenant).unwrap()
        }

        /// Les clés que bootc accepterait à cet instant.
        fn acceptees(&self) -> Vec<String> {
            let p: Value =
                serde_json::from_slice(&std::fs::read(self.0.join("etc/policy.json")).unwrap()).unwrap();
            assert_eq!(p["default"][0]["type"], "reject");
            let regle = &p["transports"]["docker"]["exemple.invalid/abib"][0];
            let chemins = regle["keyPaths"].as_array().cloned().unwrap_or_default();
            assert!(!chemins.is_empty() || regle["type"] == "reject");
            chemins
                .iter()
                .map(|c| std::fs::read_to_string(c.as_str().unwrap()).unwrap().trim().to_owned())
                .collect()
        }

        fn publique(&self, nom: &str) -> String {
            std::fs::read_to_string(self.0.join(format!("{nom}.pub"))).unwrap().trim().to_owned()
        }
    }

    impl Drop for Banc {
        fn drop(&mut self) {
            let _ = std::fs::remove_dir_all(&self.0);
        }
    }

    impl Gardien {
        fn rafraichir_par(&mut self, horloge: i64, lire: impl Fn(&str) -> Option<Enveloppe>) -> bool {
            let recus = self.adresses().map(|a| lire(&a));
            self.recevoir(horloge, recus)
        }
    }

    fn sert(liste: &Enveloppe, versions: &Enveloppe) -> impl Fn(&str) -> Option<Enveloppe> {
        let (l, v) = (liste.clone(), versions.clone());
        move |adresse| Some(if adresse == "liste.json" { l.clone() } else { v.clone() })
    }

    pub(crate) fn machine(courante: &str, proposee: &str) -> Machine {
        let v = |n: &str| Version { nom: n.into(), empreinte: format!("sha256:{n}") };
        Machine {
            canal: "stable".into(),
            courante: v(courante),
            proposee: Some(v(proposee)),
            ..Machine::default()
        }
    }

    pub(crate) const JANVIER: i64 = 1_798_761_600;
    pub(crate) const RACINES: &[&str] = &["racine-1", "racine-2"];

    #[test]
    fn pub_s3_rotation_apres_un_vol() {
        let banc = Banc::neuf("rotation");
        let avant = banc.liste("1", "2027-01-01", "vieille", RACINES);
        let mut g = banc.gardien(JANVIER);
        assert!(banc.acceptees().is_empty(), "sans liste, rien ne passe");
        assert!(g.rafraichir_par(JANVIER, sert(&avant, &banc.versions("1", "2027-01-01", "2027.01.1"))));
        assert_eq!(banc.acceptees(), [banc.publique("vieille")]);
        assert_eq!((g.valable(JANVIER), g.juger(&machine("2027.01.1", "2027.01.1"))), (Ok(()), Ok(())));
        // Le voleur sert une version de numéro supérieur, bien signée par la clé volée : personne ne l'annonce.
        assert_eq!(g.juger(&machine("2027.01.1", "2027.09.9")), Err(Refus::Ecart));
        // La machine dort, saute deux versions, redémarre, et lit la nouvelle liste. Aucun geste.
        drop(g);
        let mut g = banc.gardien(JANVIER + 30 * JOUR);
        assert_eq!(banc.acceptees(), [banc.publique("vieille")], "gardée d'un démarrage à l'autre");
        let apres = banc.liste("2", "2027-02-01", "neuve", RACINES);
        let etat = banc.versions("4", "2027-02-01", "2027.02.2");
        assert!(g.rafraichir_par(JANVIER + 31 * JOUR, sert(&apres, &etat)));
        assert_eq!(banc.acceptees(), [banc.publique("neuve")], "la clé volée ne signe plus rien");
        assert_eq!(g.juger(&machine("2027.01.1", "2027.02.2")), Ok(()));
        // On lui rejoue l'ancienne liste, puis une liste signée par une seule racine : rien ne bouge.
        for fausse in [avant, banc.liste("9", "2027-02-02", "vieille", &["racine-1", "etrangere"])] {
            g.rafraichir_par(JANVIER + 32 * JOUR, sert(&fausse, &etat));
            assert_eq!(banc.acceptees(), [banc.publique("neuve")]);
        }
    }

    #[test]
    fn pub_011_une_panne_n_oublie_rien_et_ferme() {
        let banc = Banc::neuf("panne");
        let (une, deux) = (
            banc.liste("1", "2027-01-01", "vieille", RACINES),
            banc.liste("2", "2027-01-02", "neuve", RACINES),
        );
        let etat = banc.versions("1", "2027-01-01", "2027.01.1");
        banc.gardien(JANVIER).rafraichir_par(JANVIER, sert(&deux, &etat));
        let memoire = banc.0.join("var/confiance.json");
        let ecrite = std::fs::read(&memoire).unwrap();
        // Un dossier à la place du fichier : la lecture échoue sans que le texte soit abîmé.
        std::fs::rename(&memoire, banc.0.join("ailleurs")).unwrap();
        std::fs::create_dir(&memoire).unwrap();
        let mut g = banc.gardien(JANVIER);
        assert_eq!(g.valable(JANVIER), Err(Refus::Panne));
        g.rafraichir_par(JANVIER, sert(&une, &etat));
        assert_eq!(
            banc.acceptees(),
            [banc.publique("neuve")],
            "l'ancienne liste ne passe pas pendant la panne"
        );
        std::fs::remove_dir(&memoire).unwrap();
        std::fs::rename(banc.0.join("ailleurs"), &memoire).unwrap();
        g.rafraichir_par(JANVIER, sert(&une, &etat));
        assert_eq!((g.valable(JANVIER), std::fs::read(&memoire).unwrap()), (Ok(()), ecrite));
        assert_eq!(banc.acceptees(), [banc.publique("neuve")]);
        // Un texte abîmé se met de côté : la machine ne reste pas fermée pour toujours.
        std::fs::write(&memoire, "{").unwrap();
        assert_eq!(banc.gardien(JANVIER).valable(JANVIER), Err(Refus::Signature));
        assert!(banc.0.join("var/confiance.abime").exists());
    }

    /// La mémoire ne s'écrit pas, ou s'abîme : hors ligne, la clé révoquée ne revient ni d'elle, ni de l'image.
    #[test]
    fn pub_011_une_revocation_ne_s_oublie_jamais() {
        let banc = Banc::neuf("oubli");
        let (une, deux) = (
            banc.liste("1", "2027-01-01", "vieille", RACINES),
            banc.liste("2", "2027-01-02", "neuve", RACINES),
        );
        let etat = banc.versions("1", "2027-01-01", "2027.01.1");
        abib_etat::garder(&banc.0.join("fiches/liste.json"), &une).unwrap();
        let mut g = banc.gardien(JANVIER);
        assert_eq!(banc.acceptees(), [banc.publique("vieille")]);
        let memoire = banc.0.join("var/confiance.json");
        let ancienne = std::fs::read(&memoire).unwrap();
        std::fs::remove_file(&memoire).unwrap();
        std::fs::create_dir_all(memoire.join("pleine")).unwrap();
        g.rafraichir_par(JANVIER, sert(&deux, &etat));
        assert_eq!(g.valable(JANVIER), Err(Refus::Panne), "rien ne se prépare tant que tout n'est pas écrit");
        assert_eq!(banc.acceptees(), [banc.publique("neuve")]);
        std::fs::remove_dir_all(&memoire).unwrap();
        for texte in [ancienne.as_slice(), b"{"] {
            std::fs::write(&memoire, texte).unwrap();
            let mut g = banc.gardien(JANVIER);
            assert!(banc.acceptees().is_empty(), "redémarrée hors ligne, elle refuse tout");
            assert_eq!(g.valable(JANVIER), Err(Refus::Signature));
            g.rafraichir_par(JANVIER, sert(&deux, &etat));
            assert_eq!((g.valable(JANVIER), banc.acceptees()), (Ok(()), vec![banc.publique("neuve")]));
        }
        // Le numéro perdu avec la liste : la liste de l'image ne suffit plus, celle du serveur si.
        std::fs::write(&memoire, "{").unwrap();
        std::fs::remove_file(banc.0.join("var").join(NUMERO)).unwrap();
        for _ in 0..2 {
            assert_eq!(banc.gardien(JANVIER).valable(JANVIER), Err(Refus::Signature));
        }
        let mut g = banc.gardien(JANVIER);
        g.rafraichir_par(JANVIER, sert(&deux, &etat));
        assert_eq!(banc.acceptees(), [banc.publique("neuve")]);
    }

    #[test]
    fn pub_011_une_politique_non_ecrite_ferme_tout() {
        let banc = Banc::neuf("politique");
        let etat = banc.versions("1", "2027-01-01", "2027.01.1");
        let mut g = banc.gardien(JANVIER);
        g.rafraichir_par(JANVIER, sert(&banc.liste("1", "2027-01-01", "vieille", RACINES), &etat));
        let politique = banc.0.join("etc/policy.json");
        std::fs::remove_file(&politique).unwrap();
        std::fs::create_dir_all(politique.join("pleine")).unwrap();
        let neuve = banc.liste("2", "2027-01-02", "neuve", RACINES);
        g.rafraichir_par(JANVIER, sert(&neuve, &etat));
        assert_eq!(g.valable(JANVIER), Err(Refus::Panne));
        std::fs::remove_dir_all(&politique).unwrap();
        g.rafraichir_par(JANVIER, sert(&neuve, &etat));
        assert_eq!(g.valable(JANVIER), Ok(()));
    }

    #[test]
    fn pub_001_la_cle_accepte_le_systeme_signe_qu_elle_porte() {
        let banc = Banc::neuf("cle");
        let regler = || {
            let lieu = Lieu {
                garde: banc.0.join("var/confiance.json"),
                cles: banc.0.join("var/cles"),
                politique: banc.0.join("etc/policy.json"),
            };
            Gardien::regler_la_cle_dans(&banc.0.join("fiches"), lieu).ok()
        };
        let regle = || -> Value {
            let p: Value =
                serde_json::from_slice(&std::fs::read(banc.0.join("etc/policy.json")).unwrap()).unwrap();
            assert_eq!(p["default"][0]["type"], "reject");
            p["transports"]["dir"][SUR_LA_CLE][0].clone()
        };
        assert_eq!(regler(), None);
        assert_eq!(regle()["type"], "reject", "sans liste signée, la clé n'installe rien");
        // Une liste signée par une seule racine ne donne rien non plus.
        let fausse = banc.liste("1", "2027-01-01", "vieille", &["racine-1", "etrangere"]);
        abib_etat::garder(&banc.0.join("fiches/liste.json"), &fausse).unwrap();
        assert_eq!(regler(), None);
        assert_eq!(regle()["type"], "reject");
        let liste = banc.liste("1", "2027-01-01", "vieille", RACINES);
        abib_etat::garder(&banc.0.join("fiches/liste.json"), &liste).unwrap();
        assert_eq!(regler(), Some(true));
        let vue = regle();
        assert_eq!(vue["type"], "sigstoreSigned");
        assert_eq!(vue["signedIdentity"]["dockerRepository"], "exemple.invalid/abib");
        let cle = std::fs::read_to_string(vue["keyPaths"][0].as_str().unwrap()).unwrap();
        assert_eq!(cle.trim(), banc.publique("vieille"));
        // Une machine installée n'a pas cette règle.
        banc.gardien(JANVIER);
        assert!(regle().is_null());
    }

    #[test]
    fn pub_s4_un_vieil_etat_rejoue_finit_par_se_voir() {
        let banc = Banc::neuf("retenue");
        let (liste, etat) = (
            banc.liste("1", "2027-01-01", "vieille", RACINES),
            banc.versions("1", "2027-01-01", "2027.01.1"),
        );
        let mut g = banc.gardien(JANVIER);
        for (jours, dit) in [(0, false), (20, false), (21, true)] {
            assert!(g.rafraichir_par(JANVIER + jours * JOUR, sert(&liste, &etat)));
            assert_eq!(g.retenue(JANVIER + jours * JOUR, true), dit, "{jours} jours");
        }
        assert!(!g.retenue(JANVIER + 60 * JOUR, false));
        // Une horloge revenue en 1970 ne rajeunit pas une liste. Périmée, elle ferme tout.
        assert_eq!(g.valable(0), Ok(()));
        assert_eq!(g.valable(JANVIER + 180 * JOUR), Err(Refus::Perimee));
        g.rafraichir_par(JANVIER + 180 * JOUR, |_| None);
        assert!(banc.acceptees().is_empty());
    }

    #[test]
    fn pub_s4_un_etat_deja_vieux_au_premier_contact_se_dit() {
        let banc = Banc::neuf("premier");
        let (liste, etat) = (
            banc.liste("1", "2027-01-01", "vieille", RACINES),
            banc.versions("1", "2027-01-01", "2027.01.1"),
        );
        let mut g = banc.gardien(JANVIER + 25 * JOUR);
        assert!(!g.retenue(JANVIER + 25 * JOUR, true), "rien reçu encore : on attend");
        g.rafraichir_par(JANVIER + 25 * JOUR, sert(&liste, &etat));
        assert!(g.retenue(JANVIER + 25 * JOUR, true));
    }

    #[test]
    fn sans_cle_racine_le_gardien_se_tait() {
        let ici = std::env::temp_dir().join(format!("abib-vide-{}", std::process::id()));
        let lieu = Lieu { garde: ici.join("g"), cles: ici.join("c"), politique: ici.join("p") };
        assert!(Gardien::ouvrir_dans(&ici, lieu, 0).is_none());
        assert!(!ici.exists());
    }
}

// SPDX-License-Identifier: GPL-3.0-or-later
//! Les décisions de la sauvegarde : quand, quoi, et ce que l'on a le droit d'en dire. Sans entrée ni sortie.
use std::time::Duration;

use std::path::Path;

use serde::{Deserialize, Serialize};

pub(crate) const JOUR: i64 = 86_400;
/// Un avis discret par mois au plus (SAU-009).
const MOIS: i64 = 30 * JOUR;
/// Sans les signes que l'on confond à la main : I, L, O, U, 0 et 1.
const ALPHABET: &[u8; 30] = b"23456789ABCDEFGHJKMNPQRSTVWXYZ";
const GROUPES: usize = 6;
const GROUPE: usize = 5;
/// Fichiers relus après chaque sauvegarde.
pub(crate) const ECHANTILLON: usize = 12;
/// Au-delà, un seul fichier tiré ferait relire des heures.
pub(crate) const GROS: u64 = 200_000_000;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub(crate) enum Genre {
    Disque,
    Partage,
    S3,
}

impl Genre {
    pub(crate) fn lire(texte: &str) -> Option<Self> {
        match texte {
            "disque" => Some(Self::Disque),
            "partage" => Some(Self::Partage),
            "s3" => Some(Self::S3),
            _ => None,
        }
    }

    pub(crate) const fn nom(self) -> &'static str {
        match self {
            Self::Disque => "disque",
            Self::Partage => "partage",
            Self::S3 => "s3",
        }
    }
}

/// Trois dates, jamais confondues (SAU-005). Zéro : jamais.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub(crate) struct Destination {
    pub(crate) id: String,
    pub(crate) nom: String,
    pub(crate) genre: Genre,
    /// Dossier d'un partage, adresse S3, ou chemin sous le point de montage d'un disque.
    pub(crate) lieu: String,
    #[serde(default)]
    pub(crate) uuid: String,
    /// La clé a été retapée depuis le papier (SAU-003).
    #[serde(default)]
    pub(crate) confirmee: bool,
    #[serde(default)]
    pub(crate) ajoutee: i64,
    #[serde(default)]
    pub(crate) terminee: i64,
    #[serde(default)]
    pub(crate) echantillon: i64,
    #[serde(default)]
    pub(crate) complete: i64,
    #[serde(default)]
    pub(crate) allegee: i64,
    #[serde(default)]
    pub(crate) echecs: u32,
    #[serde(default)]
    pub(crate) essai: i64,
    #[serde(default)]
    pub(crate) cause: String,
    /// Un essai a commencé et n'est pas allé au bout : ses octets déjà copiés peuvent resservir.
    #[serde(default)]
    pub(crate) inachevee: bool,
    /// Fichiers que la dernière vérification complète a trouvés abîmés.
    #[serde(default)]
    pub(crate) abimes: Vec<String>,
    /// Fichiers que la dernière sauvegarde n'a pas pu lire.
    #[serde(default)]
    pub(crate) illisibles: Vec<String>,
    /// Écrit par une version plus récente : rendu tel quel (CTR-007).
    #[serde(flatten)]
    pub(crate) inconnu: serde_json::Map<String, serde_json::Value>,
}

pub(crate) const ABIMEE: &str = "erreur-sauvegarde-abimee";

impl Destination {
    pub(crate) fn nouvelle(
        id: String,
        nom: String,
        genre: Genre,
        lieu: String,
        uuid: String,
        maintenant: i64,
    ) -> Self {
        Self {
            id,
            nom,
            genre,
            lieu,
            uuid,
            confirmee: false,
            ajoutee: maintenant,
            terminee: 0,
            echantillon: 0,
            complete: 0,
            allegee: 0,
            echecs: 0,
            essai: 0,
            cause: String::new(),
            inachevee: false,
            abimes: Vec::new(),
            illisibles: Vec::new(),
            inconnu: serde_json::Map::new(),
        }
    }

    pub(crate) fn reussir(&mut self, maintenant: i64, illisibles: Vec<String>) {
        self.terminee = maintenant;
        self.essai = maintenant;
        self.inachevee = false;
        // Cent suffisent pour prévenir.
        self.illisibles = illisibles.into_iter().take(100).collect();
        // Une copie de plus ne répare rien : seule une relecture complète et saine efface l'alerte (SAU-S2).
        if self.abimes.is_empty() {
            self.echecs = 0;
            self.cause.clear();
        }
    }

    /// Le résultat d'une relecture complète.
    pub(crate) fn relue(&mut self, maintenant: i64, abimes: Vec<String>) {
        self.abimes = abimes;
        if self.abimes.is_empty() {
            self.complete = maintenant;
            if self.cause == ABIMEE {
                self.echecs = 0;
                self.cause.clear();
            }
        }
    }

    pub(crate) fn echouer(&mut self, maintenant: i64, cause: &str) {
        self.essai = maintenant;
        self.echecs = self.echecs.saturating_add(1);
        if cause == ABIMEE && self.abimes.is_empty() {
            // Trouvé par l'échantillon : on ne sait pas encore quels fichiers sont touchés.
            self.abimes.push(".".into());
        }
        // Une destination débranchée ne fait pas oublier qu'elle est abîmée.
        if self.abimes.is_empty() || cause == ABIMEE {
            cause.clone_into(&mut self.cause);
        }
    }

    /// Une fois par jour, et pas plus d'un essai par heure après un échec.
    pub(crate) const fn due(&self, maintenant: i64) -> bool {
        self.confirmee && maintenant - self.terminee >= JOUR && maintenant - self.essai >= 3600
    }

    pub(crate) const fn a_alleger(&self, maintenant: i64) -> bool {
        maintenant - self.allegee >= MOIS
    }

    /// Une sauvegarde abîmée garde toutes ses versions : l'ancienne est peut-être la seule bonne (SAU-S2, C1).
    pub(crate) fn allegeable(&self) -> bool {
        self.abimes.is_empty()
    }

    /// La vérification complète se propose, elle ne se lance pas seule : elle relit tout (SAU-004).
    pub(crate) fn verification_proposee(&self, maintenant: i64) -> bool {
        self.terminee > 0 && maintenant - self.complete.max(self.ajoutee) >= MOIS
    }
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub(crate) struct Registre {
    schema: u32,
    #[serde(default)]
    pub(crate) destinations: Vec<Destination>,
    /// Les disques déjà proposés une fois (SAU-001).
    #[serde(default)]
    pub(crate) disques_vus: Vec<String>,
    /// Le dernier avis « rien depuis 30 jours ».
    #[serde(default)]
    pub(crate) rappel: i64,
    #[serde(default)]
    pub(crate) rappel_verification: i64,
    #[serde(flatten)]
    inconnu: serde_json::Map<String, serde_json::Value>,
}

impl Default for Registre {
    fn default() -> Self {
        Self {
            schema: 1,
            destinations: Vec::new(),
            disques_vus: Vec::new(),
            rappel: 0,
            rappel_verification: 0,
            inconnu: serde_json::Map::new(),
        }
    }
}

impl Registre {
    pub(crate) fn trouver(&mut self, id: &str) -> Option<&mut Destination> {
        self.destinations.iter_mut().find(|d| d.id == id)
    }

    /// Qui n'a rien configuré n'est pas relancé : il a déjà vu la proposition au branchement.
    pub(crate) fn rappel_du(&self, maintenant: i64) -> bool {
        let derniere = self.destinations.iter().map(|d| d.terminee.max(d.ajoutee)).max();
        derniere.is_some_and(|d| maintenant - d >= MOIS) && maintenant - self.rappel >= MOIS
    }

    pub(crate) fn verification_due(&self, maintenant: i64) -> bool {
        self.destinations.iter().any(|d| d.verification_proposee(maintenant))
            && maintenant - self.rappel_verification >= MOIS
    }
}

/// Six groupes de cinq signes : plus de 140 bits, recopiables à la main.
pub(crate) fn nouvelle_cle(hasard: &[u8; GROUPES * GROUPE]) -> String {
    let signe = |o: &u8| ALPHABET.get(usize::from(*o) % ALPHABET.len()).copied().map_or('2', char::from);
    let groupes: Vec<String> = hasard.chunks(GROUPE).map(|g| g.iter().map(signe).collect()).collect();
    groupes.join("-")
}

/// La clé telle qu'elle a été donnée, quelle que soit la façon de la retaper.
pub(crate) fn ranger_cle(tapee: &str) -> String {
    let signes: Vec<char> =
        tapee.chars().filter(|c| !c.is_whitespace() && *c != '-').flat_map(char::to_uppercase).collect();
    if signes.len() != GROUPES * GROUPE {
        // La clé d'un dépôt créé ailleurs reste comme elle est.
        return tapee.trim().to_owned();
    }
    signes.chunks(GROUPE).map(|g| g.iter().collect::<String>()).collect::<Vec<_>>().join("-")
}

/// Ce que l'on ne garde pas, et pourquoi (SAU-007). Chemins sous le dossier personnel.
pub(crate) const EXCLUS: [(&str, &str); 8] = [
    ("caches", ".cache"),
    ("caches", ".var/app/*/cache"),
    ("corbeille", ".local/share/Trash"),
    ("applications", ".local/share/flatpak"),
    ("applications", ".local/share/containers"),
    // La clé ne se range pas dans le coffre qu'elle ouvre.
    ("cle", ".local/state/abib/sauvegarde"),
    ("caches", ".local/share/baloo"),
    ("caches", ".mozilla/firefox/*/storage/default/*/cache"),
];

/// Un disque de machine virtuelle : le copier pendant qu'il change donne une copie inutilisable.
pub(crate) fn est_machine(nom: &str) -> bool {
    [".qcow2", ".vdi", ".vmdk", ".vhdx", ".img", ".raw"].iter().any(|s| nom.to_lowercase().ends_with(s))
}

/// Un chemin contient l'autre, ou c'est le même.
pub(crate) fn se_touchent(a: &str, b: &str) -> bool {
    Path::new(a).starts_with(b) || Path::new(b).starts_with(a)
}

/// Ce chemin est-il dans ce que la table exclut ? Un `*` y vaut un nom.
pub(crate) fn exclu(modele: &str, chemin: &str) -> bool {
    let mut noms = chemin.split('/');
    modele.split('/').all(|m| noms.next().is_some_and(|n| m == "*" || m == n))
}

/// Un motif restic qui désigne ce chemin et lui seul.
pub(crate) fn motif(relatif: &str) -> String {
    let mut motif = String::from("/");
    for lettre in relatif.trim_start_matches("./").trim_matches('/').chars() {
        if matches!(lettre, '*' | '?' | '[' | '\\') {
            motif.push('\\');
        }
        motif.push(lettre);
    }
    motif
}

/// Le même, dans un fichier de motifs, où `$` s'étend et où le chemin est absolu.
pub(crate) fn ligne_exclue(maison: &str, relatif: &str) -> String {
    format!("{maison}/{relatif}").replace('$', "$$")
}

pub(crate) fn relatif_sur(chemin: &str) -> bool {
    !chemin.is_empty()
        && !chemin.starts_with('/')
        && !chemin.split('/').any(|m| m == "..")
        && !chemin.contains('\0')
}

/// La clé de texte de ce que restic a répondu.
pub(crate) fn traduire(texte: &str, code: i32) -> &'static str {
    let bas = texte.to_lowercase();
    let dit = |mots: &[&str]| mots.iter().any(|m| bas.contains(m));
    if code == 12 || dit(&["wrong password", "no key found"]) {
        "erreur-sauvegarde-cle"
    } else if dit(&["no space left", "disk quota exceeded"]) {
        "erreur-sauvegarde-place"
    } else if dit(&[
        "read-only file system",
        "permission denied",
        "accessdenied",
        "access denied",
        "invalidaccesskeyid",
        "access key id you provided",
        "request signature we calculated",
    ]) {
        "erreur-sauvegarde-refus"
    } else if dit(&["input/output error", "no such device", "transport endpoint"]) {
        "erreur-sauvegarde-debranchee"
    } else if dit(&[
        "no such host",
        "connection refused",
        "i/o timeout",
        "network is unreachable",
        "tls:",
        "dial tcp",
    ]) {
        "erreur-sauvegarde-reseau"
    } else if code == 11 || dit(&["already locked"]) {
        "erreur-sauvegarde-occupee"
    } else if code == 10 || dit(&["is there a repository", "does not exist"]) {
        "erreur-sauvegarde-introuvable"
    } else if dit(&[
        "ciphertext verification failed",
        "invalid data",
        "does not match",
        "unexpected eof",
        "load(",
    ]) {
        "erreur-sauvegarde-abimee"
    } else {
        "erreur-sauvegarde-inconnue"
    }
}

/// restic réessaie un quart d'heure, même un accès refusé. Un refus ne passera pas. Un réseau absent dès le départ non
/// plus : la personne l'apprend, et la copie reprendra. Coupé en plein travail, il a le temps de revenir.
pub(crate) fn vaine(ligne: &str, avance: bool, depuis: Duration) -> bool {
    const PATIENCE: Duration = Duration::from_secs(8);
    ligne.contains("returned error, retrying after")
        && match traduire(ligne, 1) {
            "erreur-sauvegarde-refus" => true,
            "erreur-sauvegarde-reseau" => !avance && depuis > PATIENCE,
            _ => false,
        }
}

/// restic travaillait-il avant ses plaintes ? `check`, `prune` et `repair` ne disent rien avant la fin : seul le moment
/// des plaintes le montre. Sans réseau dès le départ, elles commencent tout de suite et se suivent de près.
#[derive(Debug, Default)]
pub(crate) struct Plaintes {
    travaillait: bool,
    derniere: Option<Duration>,
}

impl Plaintes {
    /// Une plainte arrivée `depuis` le lancement. Vrai : restic avait déjà atteint le dépôt.
    pub(crate) fn entendre(&mut self, ligne: &str, depuis: Duration) -> bool {
        const TOT: Duration = Duration::from_secs(8);
        /// Un service qui ne répond rien ne se plaint qu'au bout de ce délai.
        const MUET: Duration = Duration::from_secs(40);
        if ligne.contains("returned error, retrying after") {
            let muet = ["i/o timeout", "deadline exceeded", "TLS handshake timeout"];
            let permis = if muet.iter().any(|m| ligne.contains(m)) { MUET } else { TOT };
            let calme = match self.derniere {
                None => depuis > permis,
                // Le réseau est revenu entre les deux : restic attend deux fois plus à chaque essai, à partir d'une seconde.
                Some(avant) => depuis.saturating_sub(avant) > avant.max(TOT) * 2 + permis,
            };
            self.travaillait |= calme;
            self.derniere = Some(depuis);
        }
        self.travaillait
    }
}

/// Le fichier dont parle une plainte de restic. `Some(None)` : une erreur, mais sans dire où.
pub(crate) fn illisible(ligne: &str) -> Option<Option<String>> {
    let v: serde_json::Value = serde_json::from_str(ligne).ok()?;
    let nom = v.get("item").and_then(|i| i.as_str()).filter(|n| !n.is_empty());
    let erreur = v.get("message_type").and_then(|m| m.as_str()) == Some("error");
    (erreur || nom.is_some()).then(|| nom.map(str::to_owned))
}

/// Les fichiers que restic n'a pas pu lire. Tous, sans borne : ce qui manque ici, « Remplacer » l'écraserait (SAU-008).
#[cfg(test)]
pub(crate) fn illisibles(erreurs: &str) -> Vec<String> {
    erreurs.lines().filter_map(illisible).flatten().collect()
}

/// Ce que restic déclare abîmé ou absent : « pack <empreinte> … [blob <empreinte>: … ».
/// Un paquet mêle des centaines de fichiers. Les morceaux, quand ils sont nommés, disent lesquels.
pub(crate) fn abimes(texte: &str) -> Vec<(String, Vec<String>)> {
    let empreinte = |suite: &str| {
        let nom: String = suite.chars().take_while(char::is_ascii_hexdigit).collect();
        (nom.len() == 64).then_some(nom)
    };
    let mut paquets: Vec<(String, Vec<String>)> = Vec::new();
    for suite in texte.split("pack ").skip(1) {
        let Some(nom) = empreinte(suite) else { continue };
        if !paquets.iter().any(|(p, _)| *p == nom) {
            paquets.push((nom, suite.split("blob ").skip(1).filter_map(empreinte).collect()));
        }
    }
    paquets
}

/// Un tirage qui ne connaît pas d'avance le nombre de fichiers.
#[derive(Debug)]
pub(crate) struct Tirage<T> {
    pub(crate) tires: Vec<T>,
    vus: u64,
    graine: u64,
}

impl<T> Tirage<T> {
    pub(crate) const fn nouveau(graine: u64) -> Self {
        Self { tires: Vec::new(), vus: 0, graine: graine | 1 }
    }

    pub(crate) fn voir(&mut self, valeur: T) {
        self.vus += 1;
        if self.tires.len() < ECHANTILLON {
            self.tires.push(valeur);
            return;
        }
        self.graine ^= self.graine << 13;
        self.graine ^= self.graine >> 7;
        self.graine ^= self.graine << 17;
        let rang = usize::try_from(self.graine % self.vus).unwrap_or(usize::MAX);
        if let Some(place) = self.tires.get_mut(rang) {
            *place = valeur;
        }
    }
}

/// Un montage lu dans `/proc/self/mountinfo` : point de montage, type, source, écriture possible.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Montage {
    pub(crate) point: String,
    pub(crate) forme: String,
    pub(crate) source: String,
    pub(crate) ecriture: bool,
}

fn sans_echappement(texte: &str) -> String {
    ["\\040", "\\011", "\\012", "\\134"]
        .iter()
        .zip([" ", "\t", "\n", "\\"])
        .fold(texte.to_owned(), |t, (de, vers)| t.replace(de, vers))
}

pub(crate) fn montages(texte: &str) -> Vec<Montage> {
    let un = |ligne: &str| {
        let (avant, apres) = ligne.split_once(" - ")?;
        let mut avant = avant.split(' ').skip(4);
        let (point, options) = (avant.next()?, avant.next()?);
        let mut apres = apres.split(' ');
        Some(Montage {
            point: sans_echappement(point),
            forme: apres.next()?.to_owned(),
            source: sans_echappement(apres.next()?),
            ecriture: options.split(',').any(|o| o == "rw")
                && apres.next().is_none_or(|o| !o.split(',').any(|o| o == "ro")),
        })
    };
    texte.lines().filter_map(un).collect()
}

/// Un disque que la personne a branché, et sur lequel on peut écrire.
pub(crate) fn amovible(m: &Montage) -> bool {
    m.ecriture
        && m.source.starts_with("/dev/")
        && ["/run/media/", "/media/"].iter().any(|r| m.point.starts_with(r))
        && !matches!(m.forme.as_str(), "iso9660" | "udf" | "squashfs" | "erofs")
}

#[cfg(test)]
mod essais {
    use super::*;

    fn une() -> Destination {
        Destination::nouvelle(
            "a".into(),
            "Disque bleu".into(),
            Genre::Disque,
            "Sauvegarde ABIB".into(),
            "U".into(),
            0,
        )
    }

    #[test]
    fn sau_008_aucun_fichier_illisible_n_est_oublie() {
        let dit: String = (0..150)
            .map(|n| format!("{{\"message_type\":\"error\",\"item\":\"/home/awa/{n}.odt\"}}\npas du json\n"))
            .collect();
        let lus = illisibles(&dit);
        assert_eq!((lus.len(), lus.last().map(String::as_str)), (150, Some("/home/awa/149.odt")));
    }

    #[test]
    fn la_cle_se_recopie_sans_ambiguite() {
        let mut hasard = [0; 30];
        for (i, o) in hasard.iter_mut().enumerate() {
            *o = u8::try_from(i * 8 + 3).unwrap();
        }
        let cle = nouvelle_cle(&hasard);
        assert_eq!(cle.len(), 35);
        assert!(!cle.contains(['I', 'L', 'O', 'U', '0', '1']));
        assert_eq!(ranger_cle(&format!("  {} ", cle.to_lowercase().replace('-', " "))), cle);
        assert_eq!(ranger_cle("Motdepasse d'ailleurs"), "Motdepasse d'ailleurs");
    }

    #[test]
    fn sau_s3_trois_echecs_ne_touchent_pas_les_dates() {
        let mut d = une();
        d.confirmee = true;
        d.reussir(3 * JOUR, Vec::new());
        d.complete = 2 * JOUR;
        for j in 4..7 {
            assert!(d.due(j * JOUR));
            d.echouer(j * JOUR, "erreur-sauvegarde-place");
            assert!(!d.due(j * JOUR + 60));
        }
        assert_eq!((d.terminee, d.complete, d.echecs), (3 * JOUR, 2 * JOUR, 3));
        assert_eq!(d.cause, "erreur-sauvegarde-place");
        assert_eq!(d.echantillon, 0);
    }

    #[test]
    fn sau_s2_seule_une_relecture_saine_efface_l_alerte() {
        let mut d = une();
        d.reussir(JOUR, Vec::new());
        d.relue(2 * JOUR, vec!["Documents/a".into()]);
        d.echouer(2 * JOUR, ABIMEE);
        d.reussir(3 * JOUR, Vec::new());
        d.echouer(4 * JOUR, "erreur-sauvegarde-debranchee");
        assert_eq!((d.cause.as_str(), d.complete, d.abimes.len()), (ABIMEE, 0, 1));
        d.relue(5 * JOUR, Vec::new());
        assert_eq!((d.cause.as_str(), d.echecs, d.complete), ("", 0, 5 * JOUR));
        // L'échantillon trouve un dommage : la copie du lendemain ne l'efface pas non plus.
        d.echouer(6 * JOUR, ABIMEE);
        d.reussir(7 * JOUR, Vec::new());
        assert_eq!(d.cause, ABIMEE);
    }

    #[test]
    fn sau_s2_une_sauvegarde_abimee_garde_ses_versions() {
        let mut d = une();
        assert!(d.allegeable());
        d.relue(JOUR, vec!["Documents/a".into()]);
        d.reussir(2 * JOUR, Vec::new());
        assert!(!d.allegeable(), "un échantillon réussi ne répare rien");
        d.relue(3 * JOUR, Vec::new());
        assert!(d.allegeable());
    }

    #[test]
    fn sau_008_un_chemin_exclu_se_reconnait() {
        assert!(exclu(".local/share/containers", ".local/share/containers/storage/a"));
        assert!(exclu(".var/app/*/cache", ".var/app/org.x/cache/a"));
        assert!(!exclu(".var/app/*/cache", ".var/app/org.x/data") && !exclu(".cache", ".cachette"));
        assert!(!exclu(".local/share/containers", ".local/share"));
    }

    #[test]
    fn deux_chemins_se_touchent() {
        assert!(se_touchent("VMs", "VMs/a.qcow2") && se_touchent("VMs/a.qcow2", "VMs"));
        assert!(!se_touchent("VM", "VMs/a.qcow2"));
    }

    #[test]
    fn sans_cle_confirmee_rien_ne_part_seul() {
        assert!(!une().due(99 * JOUR));
    }

    #[test]
    fn sau_009_un_rappel_par_mois_au_plus() {
        let mut r = Registre::default();
        assert!(!r.rappel_du(99 * JOUR));
        r.destinations.push(une());
        assert!(!r.rappel_du(29 * JOUR));
        assert!(r.rappel_du(31 * JOUR));
        r.rappel = 31 * JOUR;
        assert!(!r.rappel_du(60 * JOUR));
        assert!(r.rappel_du(61 * JOUR));
    }

    #[test]
    fn un_registre_venu_du_futur_garde_ses_champs() {
        let texte = r#"{"schema":2,"neuf":7,"destinations":[{"id":"a","nom":"n","genre":"s3","lieu":"l","demain":true}]}"#;
        let r: Registre = serde_json::from_str(texte).unwrap();
        let rendu = serde_json::to_value(&r).unwrap();
        assert_eq!(rendu["neuf"], 7);
        assert_eq!(rendu["schema"], 2);
        assert_eq!(rendu["destinations"][0]["demain"], true);
    }

    #[test]
    fn un_nom_etrange_ne_designe_que_lui() {
        assert_eq!(motif("Notes [1]/a*b?.txt"), "/Notes \\[1]/a\\*b\\?.txt");
        assert_eq!(ligne_exclue("/home/a", "$x"), "/home/a/$$x");
        for mauvais in ["", "/etc", "a/../../b", "..", "a\0b"] {
            assert!(!relatif_sur(mauvais), "{mauvais:?}");
        }
        assert!(relatif_sur("Documents/a..b.txt"));
    }

    #[test]
    fn les_reponses_de_restic_ont_une_cause() {
        let cas = [
            ("Fatal: wrong password or no key found", 12, "erreur-sauvegarde-cle"),
            ("write /x: no space left on device", 1, "erreur-sauvegarde-place"),
            ("open /x: input/output error", 1, "erreur-sauvegarde-debranchee"),
            ("dial tcp: lookup s3: no such host", 1, "erreur-sauvegarde-reseau"),
            (
                "Stat: The Access Key Id you provided does not exist in our records.",
                1,
                "erreur-sauvegarde-refus",
            ),
            ("The request signature we calculated does not match", 1, "erreur-sauvegarde-refus"),
            ("autre chose", 1, "erreur-sauvegarde-inconnue"),
        ];
        for (texte, code, cle) in cas {
            assert_eq!(traduire(texte, code), cle);
        }
    }

    #[test]
    fn sau_s4_un_refus_ne_s_attend_pas_et_une_coupure_a_le_temps_de_revenir() {
        let dit = |quoi: &str| format!("Stat(<config/>) returned error, retrying after 1.3s: Stat: {quoi}");
        let (refus, reseau) =
            (dit("Access Denied."), dit("dial tcp 1.2.3.4:443: connect: connection refused"));
        let s = Duration::from_secs;
        assert!(vaine(&refus, false, s(0)) && vaine(&refus, true, s(0)));
        assert!(!vaine(&reseau, false, s(2)) && vaine(&reseau, false, s(9)));
        assert!(!vaine(&reseau, true, s(600)));
        assert!(
            !vaine("open /home/awa/x: permission denied", false, s(9)),
            "un fichier refusé n'arrête rien"
        );
    }

    /// `check` se tait jusqu'à la fin : une coupure en plein travail ne doit pas passer pour un départ sans réseau.
    #[test]
    fn sau_005_une_coupure_en_plein_travail_laisse_revenir() {
        let dit = |e: &str| format!("Load(<data/ab>, 0, 0) returned error, retrying after 1.2s: {e}");
        let refusee = dit("dial tcp 1.2.3.4:443: connect: connection refused");
        let muette = dit("dial tcp 1.2.3.4:443: i/o timeout");
        // Les secondes de chaque plainte, puis : arrêté à la dernière ?
        for (ligne, moments, arrete) in [
            (&refusee, &[0.1, 1.1, 3.0, 7.0, 15.0][..], true),
            (&refusee, &[2.0, 3.0, 6.0, 12.0][..], true),
            (&refusee, &[20.0, 21.0, 23.0, 27.0, 40.0][..], false),
            (&refusee, &[3.0, 60.0, 61.0, 70.0][..], false),
            (&muette, &[30.0][..], true),
            (&muette, &[52.0, 83.0][..], false),
        ] {
            let mut plaintes = Plaintes::default();
            let vu = moments.iter().any(|s| {
                let depuis = Duration::from_secs_f64(*s);
                let travaillait = plaintes.entendre(ligne, depuis);
                vaine(ligne, travaillait, depuis)
            });
            assert_eq!(vu, arrete, "{moments:?}");
        }
    }

    #[test]
    fn un_paquet_abime_se_reconnait_sans_ses_morceaux() {
        let (p, b) = ("a7".repeat(32), "72".repeat(32));
        let texte = format!(
            "pack {p} contains 2 errors: [blob {b}: unexpected pack id {b}]\npack {p}: does not exist"
        );
        assert_eq!(abimes(&texte), [(p, vec![b])]);
    }

    #[test]
    fn le_tirage_garde_sa_taille_et_varie() {
        let tirer = |graine| {
            let mut t = Tirage::nouveau(graine);
            (0..1000).for_each(|i| t.voir(i));
            t.tires
        };
        assert_eq!(tirer(5).len(), ECHANTILLON);
        assert_ne!(tirer(5), tirer(123_456_789));
        assert!(tirer(5).iter().any(|i| *i > 100));
    }

    #[test]
    fn seuls_les_disques_branches_et_ouverts_en_ecriture_se_proposent() {
        let texte = "36 1 8:1 / / rw - btrfs /dev/mapper/x rw\n\
            90 1 8:17 / /run/media/awa/Disque\\040bleu rw,nosuid shared:1 - exfat /dev/sdb1 rw,uid=1\n\
            91 1 8:33 / /run/media/awa/Photo ro - vfat /dev/sdc1 ro\n\
            92 1 11:0 / /run/media/awa/CD rw - iso9660 /dev/sr0 rw";
        let lus = montages(texte);
        let bons: Vec<_> = lus.iter().filter(|m| amovible(m)).collect();
        assert_eq!(bons.len(), 1);
        assert_eq!(bons[0].point, "/run/media/awa/Disque bleu");
    }
}

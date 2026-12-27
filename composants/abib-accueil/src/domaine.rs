// SPDX-License-Identifier: GPL-3.0-or-later
//! Ce qu'un premier compte a le droit d'être. Sans disque ni commande.
use serde::Deserialize;

/// Ce que l'écran d'accueil demande. Jamais écrit dans un journal : le mot de passe y est.
#[derive(Deserialize)]
pub(crate) struct Demande {
    pub(crate) nom: String,
    pub(crate) passe: String,
    pub(crate) langue: String,
    pub(crate) clavier: String,
    /// Vide : la machine garde l'heure qu'elle a.
    #[serde(default)]
    pub(crate) fuseau: String,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Refus {
    Nom,
    Passe,
    Langue,
    Clavier,
    Fuseau,
    DejaFait,
}

impl Refus {
    /// La clé du texte montré à l'écran.
    pub(crate) const fn cle(self) -> &'static str {
        match self {
            Self::Nom => "rate-nom",
            Self::Passe => "rate-passe",
            Self::Langue | Self::Clavier | Self::Fuseau => "rate",
            Self::DejaFait => "rate-deja",
        }
    }
}

const LANGUES: [&str; 2] = ["fr_FR.UTF-8", "en_US.UTF-8"];

impl Demande {
    /// Ce programme tourne en root et l'écran, non : tout ce qui en vient se vérifie.
    pub(crate) fn verifier(&self) -> Result<(), Refus> {
        qui(&self.nom, &self.passe)?;
        if !LANGUES.contains(&self.langue.as_str()) {
            return Err(Refus::Langue);
        }
        let (disposition, variante) = self.disposition();
        let sur = |t: &str| t.len() <= 16 && t.bytes().all(|b| b.is_ascii_lowercase());
        if disposition.is_empty() || !sur(disposition) || !sur(variante) {
            return Err(Refus::Clavier);
        }
        let sur = |c: u8| c.is_ascii_alphanumeric() || matches!(c, b'/' | b'_' | b'-');
        if self.fuseau.len() > 40 || self.fuseau.starts_with('-') || !self.fuseau.bytes().all(sur) {
            return Err(Refus::Fuseau);
        }
        Ok(())
    }

    /// `us-intl` : la disposition, puis la variante.
    pub(crate) fn disposition(&self) -> (&str, &str) {
        self.clavier.split_once('-').unwrap_or((&self.clavier, ""))
    }
}

/// Le nom affiché. `/etc/passwd` sépare ses champs par des deux-points et des virgules.
pub(crate) fn affiche(nom: &str) -> String {
    nom.trim().replace([':', ','], " ")
}

/// Le nom et le mot de passe d'une personne, avant qu'ils touchent un fichier du système.
pub(crate) fn qui(nom: &str, passe: &str) -> Result<(), Refus> {
    let imprimable = |t: &str| !t.chars().any(char::is_control);
    if nom.trim().is_empty() || nom.chars().count() > 60 || !imprimable(nom) {
        return Err(Refus::Nom);
    }
    if passe.is_empty() || passe.len() > 512 || !imprimable(passe) {
        return Err(Refus::Passe);
    }
    Ok(())
}

fn simple(c: char) -> &'static str {
    match c {
        'à' | 'á' | 'â' | 'ã' | 'ä' | 'å' => "a",
        'ç' => "c",
        'è' | 'é' | 'ê' | 'ë' => "e",
        'ì' | 'í' | 'î' | 'ï' => "i",
        'ñ' | 'ŋ' => "n",
        'ò' | 'ó' | 'ô' | 'õ' | 'ö' => "o",
        'ù' | 'ú' | 'û' | 'ü' => "u",
        'ý' | 'ÿ' => "y",
        'œ' => "oe",
        'æ' => "ae",
        'ß' => "ss",
        _ => "",
    }
}

/// « Aïssatou N'Diaye » devient `aissatou`. Le prénom suffit, et un nom pris reçoit un chiffre.
pub(crate) fn identifiant(nom: &str, pris: &[String]) -> String {
    let mut base = String::new();
    for mot in nom.split_whitespace() {
        for c in mot.to_lowercase().chars() {
            if c.is_ascii_alphanumeric() { base.push(c) } else { base.push_str(simple(c)) }
        }
        if !base.is_empty() {
            break;
        }
    }
    let base: String = base.trim_start_matches(|c: char| c.is_ascii_digit()).chars().take(24).collect();
    let base = if base.is_empty() { "moi".to_owned() } else { base };
    let libre = |n: &String| !pris.contains(n);
    std::iter::once(base.clone()).chain((2..).map(|i: u32| format!("{base}{i}"))).find(libre).unwrap_or(base)
}

/// Les comptes d'un fichier `passwd` : nom et numéro.
pub(crate) fn comptes(passwd: &str) -> Vec<(String, u32)> {
    let lire = |ligne: &str| {
        let mut champs = ligne.split(':');
        Some((champs.next()?.to_owned(), champs.nth(1)?.parse().ok()?))
    };
    passwd.lines().filter_map(lire).collect()
}

/// La seconde ligne de la marque : le dossier personnel n'existait pas avant ce compte.
const DOSSIER_NEUF: &str = "dossier neuf";

/// Un compte commencé, dont on ne sait pas s'il a été fini.
#[derive(Debug, PartialEq, Eq)]
pub(crate) struct Inacheve<'a> {
    pub(crate) nom: &'a str,
    dossier_neuf: bool,
}

/// Ce que la marque retient avant de créer un compte.
pub(crate) fn marquer(nom: &str, dossier_absent: bool) -> String {
    if dossier_absent { format!("{nom}\n{DOSSIER_NEUF}\n") } else { format!("{nom}\n") }
}

/// Lit la marque. Sans la seconde ligne, on ne sait pas : le dossier reste.
pub(crate) fn inacheve(marque: &str) -> Inacheve<'_> {
    let mut lignes = marque.lines().map(str::trim);
    let nom = lignes.next().unwrap_or_default();
    Inacheve { nom, dossier_neuf: lignes.next() == Some(DOSSIER_NEUF) }
}

impl<'a> Inacheve<'a> {
    /// Les mots de `userdel`.
    pub(crate) fn retirer(&self) -> Vec<&'a str> {
        if self.dossier_neuf { vec!["--remove", "--", self.nom] } else { vec!["--", self.nom] }
    }
}

/// Une personne, pas un service.
pub(crate) const fn personne(numero: u32) -> bool {
    numero >= 1000 && numero < 60_000
}

/// Le numéro du compte à créer. Son dossier est déjà là : il reprend le sien. Sinon, un numéro que personne n'a sur
/// ses fichiers : deux comptes recréés dans l'autre ordre ne s'échangent pas leurs documents (SEC-S4).
pub(crate) fn numero_libre(nom: &str, dossiers: &[(String, u32)]) -> u32 {
    let ici = dossiers.iter().find(|(n, uid)| n == nom && personne(*uid));
    ici.map_or_else(
        || {
            let pris: Vec<u32> = dossiers.iter().map(|(_, uid)| *uid).filter(|n| personne(*n)).collect();
            let suivant = pris.iter().max().map_or(1000, |n| n.saturating_add(1));
            // Le dernier numéro est pris : le premier trou, plutôt qu'un numéro réservé au système.
            if personne(suivant) {
                return suivant;
            }
            (1000..60_000).find(|n| !pris.contains(n)).unwrap_or(suivant)
        },
        |(_, uid)| *uid,
    )
}

#[cfg(test)]
mod essais {
    use super::*;

    fn demande(nom: &str, passe: &str, langue: &str, clavier: &str) -> Demande {
        let [nom, passe, langue, clavier] = [nom, passe, langue, clavier].map(str::to_owned);
        Demande { nom, passe, langue, clavier, fuseau: "Africa/Dakar".into() }
    }

    #[test]
    fn un_identifiant_se_deduit_de_tout_nom() {
        let pris = ["root".to_owned(), "awa".to_owned(), "awa2".to_owned()];
        for (nom, attendu) in [
            ("Aïssatou N'Diaye", "aissatou"),
            ("  Zoé ", "zoe"),
            ("Awa", "awa3"),
            ("Root", "root2"),
            ("李雷", "moi"),
            ("42 Bis", "moi"),
            ("O'Brien", "obrien"),
            ("Œdipe", "oedipe"),
        ] {
            assert_eq!(identifiant(nom, &pris), attendu, "{nom}");
        }
    }

    #[test]
    fn acc_s1_nom_et_mot_de_passe_suffisent() {
        assert_eq!(demande("Awa", "x", "fr_FR.UTF-8", "fr").verifier(), Ok(()));
        assert_eq!(demande(" ", "x", "fr_FR.UTF-8", "fr").verifier(), Err(Refus::Nom));
        assert_eq!(demande("Awa", "", "fr_FR.UTF-8", "fr").verifier(), Err(Refus::Passe));
    }

    #[test]
    fn rien_ne_s_injecte_dans_un_fichier_du_systeme() {
        assert_eq!(demande("Awa\nroot", "x", "fr_FR.UTF-8", "fr").verifier(), Err(Refus::Nom));
        assert_eq!(demande("Awa", "x\nroot:y", "fr_FR.UTF-8", "fr").verifier(), Err(Refus::Passe));
        assert_eq!(demande("Awa", "x", "../../x", "fr").verifier(), Err(Refus::Langue));
        assert_eq!(demande("Awa", "x", "fr_FR.UTF-8", "--help").verifier(), Err(Refus::Clavier));
        assert_eq!(affiche("A:0:0,b"), "A 0 0 b");
    }

    #[test]
    fn les_comptes_de_service_ne_sont_pas_des_personnes() {
        let lus = comptes(
            "root:x:0:0::/root:/bin/sh\nnobody:x:65534:65534::/:/x\nabime\nawa:x:1000:1000::/home/awa:/x",
        );
        assert_eq!(
            lus.iter().filter(|(_, n)| personne(*n)).map(|(n, _)| n.as_str()).collect::<Vec<_>>(),
            ["awa"]
        );
    }

    /// C1 : après une réinstallation, le dossier était là avant le compte. Défaire le compte ne touche pas aux documents.
    #[test]
    fn sec_004_defaire_un_compte_garde_un_dossier_plus_ancien_que_lui() {
        assert_eq!(inacheve(&marquer("awa", false)).retirer(), ["--", "awa"]);
        assert_eq!(inacheve(&marquer("awa", true)).retirer(), ["--remove", "--", "awa"]);
        // Une marque d'avant cette règle, ou coupée : dans le doute, le dossier reste.
        for marque in ["awa", "awa\n", "awa\ndoss"] {
            assert_eq!(inacheve(marque).retirer(), ["--", "awa"], "{marque:?}");
        }
        assert_eq!(inacheve("").nom, "");
    }

    #[test]
    fn sec_s4_chacun_retrouve_son_numero() {
        let dossiers = [("awa".to_owned(), 1000), ("moussa".to_owned(), 1001), ("lost".to_owned(), 0)];
        assert_eq!(numero_libre("moussa", &dossiers), 1001);
        assert_eq!(numero_libre("awa", &dossiers), 1000);
        assert_eq!(numero_libre("fatou", &dossiers), 1002);
        assert_eq!(numero_libre("fatou", &[]), 1000);
        let bout = [("awa".to_owned(), 1000), ("vieux".to_owned(), 59_999)];
        assert_eq!(numero_libre("fatou", &bout), 1001, "jamais un numéro réservé au système");
    }
}

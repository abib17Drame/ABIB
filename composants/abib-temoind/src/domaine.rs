// SPDX-License-Identifier: GPL-3.0-or-later
//! Quelle application se cache derrière un cgroup, ce qu'elle a envoyé, ce qui est coupé. Sans noyau.
use std::collections::{BTreeMap, VecDeque};
use std::path::PathBuf;

use serde::{Deserialize, Serialize};

/// Ce qui n'appartient à aucune application.
pub(crate) const SYSTEME: &str = "systeme";
/// Une application se montre au-delà, puis s'efface après ce silence.
pub(crate) const FENETRE: i64 = 5;

#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub(crate) struct Application {
    pub(crate) compte: u32,
    pub(crate) cle: String,
}

impl Application {
    pub(crate) fn systeme() -> Self {
        Self { compte: 0, cle: SYSTEME.into() }
    }
}

/// `\x2d` vaut un tiret dans un nom d'unité.
fn deplier(nom: &str) -> String {
    let (mut sortie, mut reste) = (Vec::new(), nom.as_bytes());
    while let Some((premier, suite)) = reste.split_first() {
        let code = suite.strip_prefix(b"x").and_then(|s| s.first_chunk::<2>()).filter(|_| *premier == b'\\');
        let octet = code.and_then(|c| u8::from_str_radix(std::str::from_utf8(c).ok()?, 16).ok());
        sortie.push(octet.unwrap_or(*premier));
        reste = if octet.is_some() { suite.get(3..).unwrap_or_default() } else { suite };
    }
    String::from_utf8_lossy(&sortie).into_owned()
}

/// L'identifiant d'application dans un nom d'unité, selon la convention de systemd et de freedesktop :
/// `app[-lanceur]-ID-HASARD.scope`, `app[-lanceur]-ID@HASARD.service`, et la tranche de chaque modèle.
pub(crate) fn identifiant(unite: &str) -> Option<String> {
    let (nom, genre) = unite.rsplit_once('.')?;
    let nom = match genre {
        "slice" => deplier(nom.strip_prefix("app-")?),
        "service" => deplier(nom.split_once('@').map_or(nom, |(avant, _)| avant)),
        "scope" => deplier(nom.rsplit_once('-')?.0),
        _ => return None,
    };
    let nom = if let Some(suite) = nom.strip_prefix("dbus-:") {
        // Lancée par le bus : `dbus-:1.2-org.exemple.App`.
        suite.split_once('-')?.1
    } else {
        nom.strip_prefix("app-")?
    };
    // Le lanceur précède l'identifiant : `flatpak-org.mozilla.firefox`, `cosmic-org.gnome.Loupe`.
    let nom = ["flatpak-", "cosmic-", "gnome-"].iter().find_map(|l| nom.strip_prefix(l)).unwrap_or(nom);
    (!nom.is_empty()).then(|| nom.to_owned())
}

/// Le compte et l'unité d'un dossier de cgroup : `user.slice/user-1000.slice/user@1000.service/app.slice/UNITE`.
pub(crate) fn situer(relatif: &str) -> Option<(u32, bool, &str)> {
    let mut morceaux = relatif.split('/');
    let compte = morceaux.nth(1)?.strip_prefix("user-")?.strip_suffix(".slice")?.parse().ok()?;
    let tranche = morceaux.nth(1)?;
    Some((compte, tranche == "app.slice", morceaux.next()?))
}

/// Ce qu'une application a envoyé depuis cinq secondes.
#[derive(Debug, Default)]
pub(crate) struct Recents(BTreeMap<Application, VecDeque<(i64, u64)>>);

impl Recents {
    pub(crate) fn ajouter(&mut self, qui: &Application, millis: i64, octets: u64) {
        self.0.entry(qui.clone()).or_default().push_back((millis, octets));
    }

    /// Vrai s'il reste quelque chose à montrer.
    pub(crate) fn vieillir(&mut self, millis: i64) -> bool {
        self.0.retain(|_, envois| {
            while envois.front().is_some_and(|(quand, _)| millis - quand > FENETRE * 1000) {
                envois.pop_front();
            }
            !envois.is_empty()
        });
        !self.0.is_empty()
    }

    pub(crate) fn de(&self, qui: &Application) -> u64 {
        self.0.get(qui).map_or(0, |e| e.iter().map(|(_, n)| n).sum())
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) struct Coupure {
    #[serde(flatten)]
    pub(crate) qui: Application,
    /// Heure universelle. Absente : jusqu'à nouvel ordre.
    pub(crate) fin: Option<i64>,
}

/// Ce qui est coupé, gardé entre deux démarrages (TEM-011).
#[derive(Debug, Default, Serialize, Deserialize)]
#[serde(default)]
pub(crate) struct Coupures {
    pub(crate) applications: Vec<Coupure>,
    /// `Super+Échap` : tout est coupé, et les caméras débranchées pour cela.
    pub(crate) tout: bool,
    pub(crate) cameras: Vec<PathBuf>,
}

impl Coupures {
    pub(crate) fn couper(&mut self, qui: Application, fin: Option<i64>) {
        self.rendre(&qui);
        self.applications.push(Coupure { qui, fin });
    }

    pub(crate) fn rendre(&mut self, qui: &Application) -> bool {
        let avant = self.applications.len();
        self.applications.retain(|c| c.qui != *qui);
        self.applications.len() < avant
    }

    /// Oublie ce qui est fini. Vrai si quelque chose a changé.
    pub(crate) fn expirer(&mut self, maintenant: i64) -> bool {
        let avant = self.applications.len();
        self.applications.retain(|c| c.fin.is_none_or(|f| f > maintenant));
        self.applications.len() < avant
    }

    pub(crate) fn de(&self, qui: &Application, maintenant: i64) -> Option<&Coupure> {
        self.applications.iter().find(|c| c.qui == *qui && c.fin.is_none_or(|f| f > maintenant))
    }

    /// La fin de la plus longue. Dedans, « absente » veut dire toujours.
    pub(crate) fn derniere(&self) -> Option<Option<i64>> {
        let mut fins = self.applications.iter().map(|c| c.fin);
        let premiere = fins.next()?;
        Some(fins.fold(premiere, |a, b| Some(a?.max(b?))))
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used, reason = "essai")]
mod essais {
    use super::*;

    #[test]
    fn le_nom_d_une_application_se_lit_dans_son_unite() {
        let cas = [
            ("app-flatpak-org.mozilla.firefox-4821.scope", Some("org.mozilla.firefox")),
            ("app-org.mozilla.firefox@aB3dE6gH.service", Some("org.mozilla.firefox")),
            (r"app-app\x2dorg.mozilla.firefox.slice", Some("org.mozilla.firefox")),
            (r"app-dbus\x2d:1.2\x2dorg.gnome.Calculator.slice", Some("org.gnome.Calculator")),
            (r"app-cosmic-com.system76.Cosmic\x2dEdit-77.scope", Some("com.system76.Cosmic-Edit")),
            ("run-r9f8.scope", None),
            ("abib-barre.service", None),
            ("app.slice", None),
            ("app-.scope", None),
        ];
        for (unite, attendu) in cas {
            assert_eq!(identifiant(unite).as_deref(), attendu, "{unite}");
        }
        let lieu = "user.slice/user-1000.slice/user@1000.service/app.slice/app-a@1.service/enfant";
        assert_eq!(situer(lieu), Some((1000, true, "app-a@1.service")));
        assert_eq!(situer("system.slice/sshd.service"), None);
    }

    #[test]
    fn cinq_secondes_de_silence_effacent() {
        let (mut r, a) = (Recents::default(), Application { compte: 1, cle: "a".into() });
        r.ajouter(&a, 0, 6_000);
        r.ajouter(&a, 3_000, 5_000);
        assert!(r.vieillir(4_900));
        assert_eq!(r.de(&a), 11_000);
        assert!(r.vieillir(7_000));
        assert_eq!(r.de(&a), 5_000);
        assert!(!r.vieillir(8_001));
    }

    #[test]
    fn une_coupure_finit_seule_et_n_en_leve_pas_une_autre() {
        let qui = |cle: &str| Application { compte: 1000, cle: cle.into() };
        let mut c = Coupures::default();
        assert_eq!(c.derniere(), None);
        c.couper(qui("a"), Some(3_600));
        c.couper(qui("a"), Some(60));
        c.couper(qui("b"), Some(90));
        assert_eq!(c.derniere(), Some(Some(90)));
        assert!(c.de(&qui("a"), 59).is_some() && c.de(&qui("a"), 60).is_none());
        c.couper(qui("c"), None);
        assert_eq!(c.derniere(), Some(None));
        assert!(c.expirer(100));
        assert_eq!(c.applications.len(), 1);
        let lu: Coupures = serde_json::from_str(&serde_json::to_string(&c).unwrap()).unwrap();
        assert_eq!(lu.applications, c.applications);
        // Un fichier d'une autre personne n'est pas la même application.
        assert!(c.de(&Application { compte: 1001, cle: "c".into() }, 0).is_none());
    }
}

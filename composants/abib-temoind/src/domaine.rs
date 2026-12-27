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

    /// Ce qu'une personne envoie sans que l'application se reconnaisse. À elle seule, jamais au système.
    pub(crate) fn sans_nom(compte: u32) -> Self {
        Self { compte, cle: SYSTEME.into() }
    }

    /// Un programme qui prend le nom du système reste un programme.
    pub(crate) fn nommee(compte: u32, cle: String) -> Self {
        Self { compte, cle: if cle == SYSTEME { format!("run-{SYSTEME}") } else { cle } }
    }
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
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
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

    /// Ferme-t-on plus que cet état ?
    fn serre(&self, avant: &Self) -> bool {
        (self.tout && !avant.tout) || self.applications.iter().any(|c| !avant.applications.contains(c))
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

/// Passe d'un état à l'autre. Couper : le noyau d'abord, et la coupure tient même disque plein. Rendre : le disque
/// d'abord, et rien ne se rouvre si la machine doit l'oublier. Une erreur dit toujours ce qui n'a pas eu lieu.
pub(crate) fn changer<T, E>(
    ici: &mut T,
    neuves: Coupures,
    lieu: fn(&mut T) -> &mut Coupures,
    garder: impl FnOnce(&mut T) -> Result<(), E>,
    appliquer: impl FnOnce(&mut T) -> Result<(), E>,
) -> Result<(), E> {
    let serre = neuves.serre(lieu(ici));
    let avant = std::mem::replace(lieu(ici), neuves);
    if serre {
        let pose = appliquer(ici);
        return pose.and(garder(ici));
    }
    if let Err(e) = garder(ici) {
        *lieu(ici) = avant;
        return Err(e);
    }
    appliquer(ici)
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
            assert_eq!(abib_machine::application_de(unite).as_deref(), attendu, "{unite}");
        }
        let lieu = "user.slice/user-1000.slice/user@1000.service/app.slice/app-a@1.service/enfant";
        assert_eq!(situer(lieu), Some((1000, true, "app-a@1.service")));
        assert_eq!(situer("system.slice/sshd.service"), None);
    }

    #[test]
    fn tem_008_disque_plein_la_coupure_tient_et_rien_ne_se_rouvre() {
        /// Ce qui est voulu, ce que le noyau applique, ce que le disque garde.
        #[derive(Default)]
        struct Faux(Coupures, bool, bool);
        let essai = |f: &mut Faux, tout: bool, plein: bool| {
            let neuves = Coupures { tout, ..Coupures::default() };
            let garder = |f: &mut Faux| {
                if plein {
                    return Err(());
                }
                f.2 = f.0.tout;
                Ok(())
            };
            changer(
                f,
                neuves,
                |f| &mut f.0,
                garder,
                |f| {
                    f.1 = f.0.tout;
                    Ok(())
                },
            )
        };
        let mut f = Faux::default();
        assert!(essai(&mut f, true, true).is_err());
        assert_eq!(
            (f.0.tout, f.1, f.2),
            (true, true, false),
            "le réseau est coupé, et on dit que ce n'est pas gardé"
        );
        essai(&mut f, true, false).unwrap();
        assert!(essai(&mut f, false, true).is_err());
        assert_eq!((f.0.tout, f.1, f.2), (true, true, true), "rien n'a été rouvert");
        essai(&mut f, false, false).unwrap();
        assert_eq!((f.0.tout, f.1, f.2), (false, false, false));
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

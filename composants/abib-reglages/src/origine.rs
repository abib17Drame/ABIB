// SPDX-License-Identifier: GPL-3.0-or-later
//! Les applications d'origine arrivent après l'installation, une par une (ADR-032). Ici, on les voit venir.
use std::sync::atomic::{AtomicU32, Ordering};
use std::time::Duration;

use abib_machine::Outil;
use abib_widgets::page::Bouton;
use abib_widgets::{Dire, Page};

use crate::applis::Reponse;
use crate::reglages::Message;

abib_textes::textes!("applications");

const UNITE: &str = "abib-applications-origine.service";
const LISTE: &str = "/usr/share/abib/applications-origine";
const FAITES: &str = "/var/lib/abib/applications-origine";
const A_COMPLETER: &str = "/var/lib/abib/applications-a-completer";
const CATALOGUE: &str = "/var/lib/flatpak/appstream/flathub";
/// Écrit par le service : l'identifiant de celle qui s'installe.
const ICI: &str = "/run/abib-applications/ici";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Marche {
    Avance,
    /// Un échec : le service recommencera seul.
    Attend,
    Pause,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Avancee {
    /// Vide tant que la première n'a pas commencé.
    ici: String,
    faites: usize,
    total: usize,
    marche: Marche,
    /// Toutes sont là, mais le catalogue ou un décodeur manque encore.
    complements: bool,
}

fn utiles(texte: &str) -> impl Iterator<Item = &str> {
    texte.lines().map(str::trim).filter(|l| !l.is_empty() && !l.starts_with('#'))
}

/// `None` : il n'y a rien à attendre.
fn avancee(liste: &str, faites: &str, ici: &str, etat: &str, complements: bool) -> Option<Avancee> {
    let marche = match etat {
        "active" | "reloading" => Marche::Avance,
        "activating" => Marche::Attend,
        "inactive" | "failed" | "deactivating" => Marche::Pause,
        _ => return None,
    };
    let total = utiles(liste).count();
    let faites = utiles(liste).filter(|id| utiles(faites).any(|f| f == *id)).count();
    let complements = complements && faites >= total;
    (faites < total || complements).then(|| Avancee {
        ici: ici.trim().to_owned(),
        faites,
        total,
        marche,
        complements,
    })
}

/// Ce que le même service télécharge en plus : sa pause doit s'offrir aussi pour cela (C3).
fn incomplet() -> bool {
    let catalogue = std::fs::read_dir(CATALOGUE)
        .is_ok_and(|d| d.flatten().any(|langue| langue.path().join("active").exists()));
    !catalogue || std::path::Path::new(A_COMPLETER).exists()
}

/// Le nom d'une application livrée, avant qu'elle soit là pour le dire.
fn nommer(id: &str) -> String {
    let fin = id.rsplit('.').next().unwrap_or(id).to_lowercase();
    textes().dire("origine-nom", &[("id", fin.into())])
}

fn relever() -> Option<Avancee> {
    // Sur la clé, le service est masqué : rien ne viendra.
    if abib_machine::sur_la_cle() {
        return None;
    }
    let lire = |chemin| std::fs::read_to_string(chemin).unwrap_or_default();
    let etat = Outil::Systemctl.lire(&["show", "-P", "ActiveState", UNITE])?;
    avancee(&lire(LISTE), &lire(FAITES), &lire(ICI), &etat, incomplet())
}

/// La dernière page ouverte. Une page quittée ne suit plus rien.
static PAGE: AtomicU32 = AtomicU32::new(0);

pub(crate) fn cesser() {
    PAGE.fetch_add(1, Ordering::Relaxed);
}

/// Tant que la page est ouverte et qu'il en manque. La liste se relit à chaque arrivée.
pub(crate) fn suivre(voix: &Dire<Message>) {
    let voix = voix.clone();
    let page = PAGE.fetch_add(1, Ordering::Relaxed).wrapping_add(1);
    std::thread::spawn(move || {
        let mut avant = None;
        loop {
            let ici = relever();
            let fini = ici.is_none();
            if PAGE.load(Ordering::Relaxed) != page {
                return;
            }
            if ici != avant {
                let arrivee = ici.as_ref().map(Avancee::faites) != avant.as_ref().map(Avancee::faites);
                voix.dire(Message::Applis(Reponse::Origine(ici.clone())));
                if avant.is_some() && arrivee {
                    voix.dire(Message::Applis(Reponse::Lues(crate::flatpak::lire())));
                }
                avant = ici;
            }
            if fini {
                return;
            }
            std::thread::sleep(Duration::from_secs(3));
        }
    });
}

/// La pause tient jusqu'au prochain démarrage : une personne qui l'oublie a quand même ses applications.
pub(crate) fn mener(reprendre: bool) -> Result<(), String> {
    Outil::Systemctl.faire(&[if reprendre { "start" } else { "stop" }, "--no-block", UNITE])
}

impl Avancee {
    fn faites(&self) -> usize {
        self.faites
    }

    #[allow(clippy::cast_precision_loss, reason = "une dizaine d'applications")]
    pub(crate) fn montrer<Q: Clone + PartialEq>(&self, page: &mut Page<Q>, pause: Q, reprendre: Q) {
        let t = textes();
        page.section(&t.dire("origine-titre", &[]));
        let (rang, total) = (self.faites + 1, self.total);
        let cle = match self.marche {
            Marche::Avance if self.complements => "complements-avance",
            Marche::Attend if self.complements => "complements-attend",
            Marche::Pause if self.complements => "complements-pause",
            Marche::Avance if self.ici.is_empty() => "origine-prepare",
            Marche::Avance => "origine-avance",
            Marche::Attend => "origine-attend",
            Marche::Pause => "origine-pause",
        };
        let nom = nommer(&self.ici);
        let phrase = t.dire(cle, &[("nom", nom.into()), ("rang", rang.into()), ("total", total.into())]);
        page.progres(Some(self.faites as f32 / total.max(1) as f32), &phrase);
        let bouton = if self.marche == Marche::Pause {
            (t.dire("origine-reprendre", &[]), Bouton::Simple, reprendre)
        } else {
            (t.dire("origine-arreter", &[]), Bouton::Simple, pause)
        };
        page.boutons([bouton]);
        page.note(&t.dire("origine-dit", &[]));
    }
}

#[cfg(test)]
mod essais {
    use super::*;

    const LISTE: &str = "# d'origine\norg.mozilla.firefox\norg.gnome.Papers\n\norg.gnome.Loupe\n";

    /// ISO-001 : ce qui manque se compte, et une application d'ailleurs ne compte pas.
    #[test]
    fn l_avancee_dit_ce_qui_manque() {
        let a = avancee(LISTE, "org.mozilla.firefox\norg.autre\n", "org.gnome.Papers\n", "active", false)
            .unwrap();
        assert_eq!((a.ici.as_str(), a.faites, a.total, a.marche), ("org.gnome.Papers", 1, 3, Marche::Avance));
        assert_eq!(avancee(LISTE, "", "", "activating", false).unwrap().marche, Marche::Attend);
        assert_eq!(avancee(LISTE, "", "", "inactive", false).unwrap().marche, Marche::Pause);
        assert_eq!(avancee(LISTE, LISTE, "", "inactive", false), None);
    }

    /// C3 : le catalogue et les décodeurs se téléchargent aussi, donc ils s'arrêtent aussi.
    #[test]
    fn c3_ce_qui_se_telecharge_encore_se_met_en_pause() {
        let a = avancee(LISTE, LISTE, "", "active", true).unwrap();
        assert!(a.complements && a.marche == Marche::Avance);
        assert!(!avancee(LISTE, "", "", "active", true).unwrap().complements, "les applications d'abord");
    }

    /// Chaque application livrée a un vrai nom, dans les deux langues, pas son identifiant.
    #[test]
    fn chaque_application_d_origine_a_un_nom() {
        let livree = include_str!("../../../image/racine/usr/share/abib/applications-origine");
        for id in utiles(livree) {
            let fin = id.rsplit('.').next().unwrap().to_lowercase();
            assert_ne!(nommer(id), fin, "{id}");
        }
    }
}

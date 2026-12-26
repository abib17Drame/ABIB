// SPDX-License-Identifier: GPL-3.0-or-later
//! Tous les réglages, chacun à un seul endroit (REG-001). Sans affichage.
use abib_machine::{Reglage, configuration, poser, preference};

use crate::ron;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Rubrique {
    Modifies,
    Reseau,
    Ecran,
    Son,
    Imprimantes,
    Clavier,
    Energie,
    Avis,
    Apparence,
    Acces,
    Applications,
    Comptes,
    Stockage,
    Versions,
    Aide,
    Assistant,
    Machine,
}

pub(crate) const RUBRIQUES: [(Rubrique, &str); 16] = [
    (Rubrique::Reseau, "rub-reseau"),
    (Rubrique::Ecran, "rub-ecran"),
    (Rubrique::Son, "rub-son"),
    (Rubrique::Imprimantes, "rub-imprimantes"),
    (Rubrique::Clavier, "rub-clavier"),
    (Rubrique::Energie, "rub-energie"),
    (Rubrique::Avis, "rub-avis"),
    (Rubrique::Apparence, "rub-apparence"),
    (Rubrique::Acces, "rub-acces"),
    (Rubrique::Applications, "rub-applications"),
    (Rubrique::Comptes, "rub-comptes"),
    (Rubrique::Stockage, "rub-stockage"),
    (Rubrique::Versions, "rub-versions"),
    (Rubrique::Aide, "rub-aide"),
    (Rubrique::Assistant, "rub-assistant"),
    (Rubrique::Machine, "rub-machine"),
];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Genre {
    Bascule,
    Curseur,
    /// Les valeurs permises. Leur nom vient des textes : `id-valeur`.
    Choix(&'static [&'static str]),
    /// Les valeurs viennent du matériel : sorties de son, définitions d'écran.
    Materiel,
}

#[derive(Clone, Copy, Debug)]
enum Source {
    /// Un état de la machine, avec échéance possible.
    Machine(Reglage),
    /// Un fichier qui ne contient que la valeur.
    Fichier(&'static str),
    /// Un champ d'un fichier de COSMIC, et le fichier d'origine complet.
    Champ(&'static str, &'static str, &'static str),
    /// Une durée de `cosmic-idle`, en minutes. 0 : jamais.
    Duree(&'static str),
    Affichage,
}

/// Un réglage. Son nom à l'écran et ses mots de recherche sont dans les textes, sous `r-id` et `m-id`.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Definition {
    pub id: &'static str,
    pub rubrique: Rubrique,
    pub genre: Genre,
    /// Vide : ce réglage n'a pas d'origine, comme le volume.
    pub origine: &'static str,
    /// Peut couper l'accès : revient seul après 15 s (REG-004).
    pub risque: bool,
    source: Source,
}

const CLAVIER: &str = "cosmic/com.system76.CosmicComp/v1/xkb_config";
const CLAVIER_ORIGINE: &str = "(rules: \"\", model: \"\", layout: \"fr\", variant: \"\", options: None, repeat_delay: 600, repeat_rate: 25)";
const PAVE: &str = "cosmic/com.system76.CosmicComp/v1/input_touchpad";
const PAVE_ORIGINE: &str = "(state: Enabled, click_method: Some(Clickfinger), disable_while_typing: Some(true), scroll_config: Some((method: None, natural_scroll: Some(true), scroll_button: None, scroll_factor: None)), tap_config: Some((enabled: true, button_map: Some(LeftRightMiddle), drag: true, drag_lock: false)))";
const ATTENTES: Genre = Genre::Choix(&["5", "10", "15", "30", "60", "0"]);

const fn reglage(
    id: &'static str,
    rubrique: Rubrique,
    genre: Genre,
    origine: &'static str,
    source: Source,
) -> Definition {
    Definition { id, rubrique, genre, origine, risque: false, source }
}

const fn risque(d: Definition) -> Definition {
    Definition { risque: true, ..d }
}

pub(crate) const CATALOGUE: &[Definition] = &[
    reglage("wifi", Rubrique::Reseau, Genre::Bascule, "true", Source::Machine(Reglage::Wifi)),
    reglage("bluetooth", Rubrique::Reseau, Genre::Bascule, "", Source::Machine(Reglage::Bluetooth)),
    reglage("reseau", Rubrique::Reseau, Genre::Bascule, "true", Source::Machine(Reglage::Reseau)),
    reglage("lumiere", Rubrique::Ecran, Genre::Curseur, "", Source::Machine(Reglage::Lumiere)),
    risque(reglage("affichage", Rubrique::Ecran, Genre::Materiel, "", Source::Affichage)),
    reglage("volume", Rubrique::Son, Genre::Curseur, "", Source::Machine(Reglage::Volume)),
    reglage("muet", Rubrique::Son, Genre::Bascule, "false", Source::Machine(Reglage::Muet)),
    reglage("sortie", Rubrique::Son, Genre::Materiel, "", Source::Machine(Reglage::Sortie)),
    risque(reglage(
        "clavier",
        Rubrique::Clavier,
        Genre::Choix(&["fr", "fr-bepo", "us", "us-intl", "gb", "be", "ch-fr", "ca"]),
        "fr",
        Source::Champ(CLAVIER, "layout", CLAVIER_ORIGINE),
    )),
    reglage(
        "langue",
        Rubrique::Clavier,
        Genre::Choix(&["fr_FR.UTF-8", "en_US.UTF-8"]),
        "fr_FR.UTF-8",
        Source::Fichier("abib/langue"),
    ),
    reglage(
        "repetition",
        Rubrique::Clavier,
        Genre::Choix(&["300", "600", "1000"]),
        "600",
        Source::Champ(CLAVIER, "repeat_delay", CLAVIER_ORIGINE),
    ),
    reglage(
        "tapoter",
        Rubrique::Clavier,
        Genre::Bascule,
        "true",
        Source::Champ(PAVE, "enabled", PAVE_ORIGINE),
    ),
    reglage(
        "defilement",
        Rubrique::Clavier,
        Genre::Bascule,
        "true",
        Source::Champ(PAVE, "natural_scroll", PAVE_ORIGINE),
    ),
    reglage(
        "paume",
        Rubrique::Clavier,
        Genre::Bascule,
        "true",
        Source::Champ(PAVE, "disable_while_typing", PAVE_ORIGINE),
    ),
    reglage(
        "energie",
        Rubrique::Energie,
        Genre::Choix(&["power-saver", "balanced", "performance"]),
        "balanced",
        Source::Machine(Reglage::Energie),
    ),
    reglage("ecran-noir", Rubrique::Energie, ATTENTES, "15", Source::Duree("screen_off_time")),
    reglage("veille-batterie", Rubrique::Energie, ATTENTES, "15", Source::Duree("suspend_on_battery_time")),
    reglage("veille-secteur", Rubrique::Energie, ATTENTES, "30", Source::Duree("suspend_on_ac_time")),
    reglage("silence", Rubrique::Avis, Genre::Bascule, "false", Source::Machine(Reglage::Silence)),
    reglage(
        "avis-verrou",
        Rubrique::Avis,
        Genre::Bascule,
        "true",
        Source::Fichier("abib/avis-caches-au-verrou"),
    ),
    reglage("nuit", Rubrique::Apparence, Genre::Bascule, "false", Source::Machine(Reglage::Nuit)),
    reglage(
        "nuit-auto",
        Rubrique::Apparence,
        Genre::Bascule,
        "false",
        Source::Fichier("cosmic/com.system76.CosmicTheme.Mode/v1/auto_switch"),
    ),
    reglage(
        "texte",
        Rubrique::Apparence,
        Genre::Choix(&["90", "100", "115", "130", "150", "200"]),
        "100",
        Source::Fichier("abib/taille-du-texte"),
    ),
    reglage("contraste", Rubrique::Acces, Genre::Bascule, "false", Source::Fichier("abib/contraste-eleve")),
    reglage("calme", Rubrique::Acces, Genre::Bascule, "false", Source::Machine(Reglage::Calme)),
    reglage("lecteur", Rubrique::Acces, Genre::Bascule, "false", Source::Fichier("abib/lecteur-d-ecran")),
    reglage(
        "fenetres-suivent",
        Rubrique::Acces,
        Genre::Bascule,
        "false",
        Source::Fichier("cosmic/com.system76.CosmicComp/v1/focus_follows_cursor"),
    ),
    reglage(
        "trouver-pointeur",
        Rubrique::Acces,
        Genre::Bascule,
        "true",
        Source::Fichier("cosmic/com.system76.CosmicComp/v1/cursor_shake_to_find"),
    ),
];

pub(crate) fn definition(id: &str) -> Option<&'static Definition> {
    CATALOGUE.iter().find(|d| d.id == id)
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Valeur {
    pub brute: String,
    /// Le fichier était illisible : la valeur d'origine le remplace (REG-008).
    pub abimee: bool,
}

/// `fr-bepo` : la disposition, puis la variante.
fn disposition(valeur: &str) -> (&str, &str) {
    valeur.split_once('-').unwrap_or((valeur, ""))
}

impl Definition {
    pub(crate) const fn echeance(&self) -> Option<Reglage> {
        match self.source {
            Source::Machine(r) => Some(r),
            _ => None,
        }
    }

    /// Voyage d'une machine à l'autre. Ni le volume, ni l'écran branché, ni ce qui demande un essai de 15 s.
    pub(crate) const fn exportable(&self) -> bool {
        !self.origine.is_empty() && !self.risque
    }

    fn permise(&self, valeur: &str) -> bool {
        match self.genre {
            Genre::Bascule => matches!(valeur, "true" | "false"),
            Genre::Curseur => valeur.parse::<u8>().is_ok_and(|v| v <= 100),
            Genre::Choix(valeurs) => valeurs.contains(&valeur),
            Genre::Materiel => !valeur.is_empty(),
        }
    }

    /// `None` : cette machine n'a pas ce réglage.
    pub(crate) fn lire(&self) -> Option<Valeur> {
        let origine = |abimee| Some(Valeur { brute: self.origine.to_owned(), abimee });
        let lue = match self.source {
            Source::Machine(r) => r.lire()?,
            Source::Fichier(chemin) => match preference(chemin) {
                Some(v) => v,
                None => return origine(false),
            },
            Source::Champ(chemin, champ, modele) => {
                let Some(texte) = preference(chemin) else { return origine(false) };
                let Some(v) = ron::lire(&texte, champ).or_else(|| ron::lire(modele, champ)) else {
                    return origine(true);
                };
                match ron::lire(&texte, "variant") {
                    // Une disposition choisie ailleurs reste vraie, même hors de notre liste.
                    Some(variante) if self.id == "clavier" => {
                        let brute = if variante.is_empty() { v } else { format!("{v}-{variante}") };
                        let abimee = brute.is_empty();
                        return if abimee { origine(false) } else { Some(Valeur { brute, abimee }) };
                    }
                    _ => v,
                }
            }
            Source::Duree(nom) => match preference(&format!("cosmic/com.system76.CosmicIdle/v1/{nom}")) {
                None => return origine(false),
                Some(t) if t == "None" => "0".into(),
                Some(t) => {
                    let ms = t
                        .strip_prefix("Some(")
                        .and_then(|t| t.strip_suffix(')'))
                        .and_then(|t| t.parse::<u32>().ok());
                    let Some(ms) = ms else { return origine(true) };
                    return Some(Valeur { brute: (ms / 60_000).to_string(), abimee: false });
                }
            },
            Source::Affichage => return crate::ecran::lire().map(|brute| Valeur { brute, abimee: false }),
        };
        if self.permise(&lue) {
            return Some(Valeur { brute: lue, abimee: false });
        }
        if self.origine.is_empty() { None } else { origine(true) }
    }

    pub(crate) fn ecrire(&self, valeur: &str) -> Result<(), String> {
        let connue = self.permise(valeur)
            || self.id == "clavier" && valeur.chars().all(|c| c.is_ascii_alphanumeric() || c == '-');
        if !connue {
            return Err(format!("{} : valeur refusée", self.id));
        }
        let garder = |chemin: &str, texte: &str| poser(chemin, texte).map_err(|e| e.to_string());
        match self.source {
            Source::Machine(r) => r.ecrire(valeur),
            Source::Fichier(chemin) => {
                garder(chemin, valeur)?;
                if self.id == "lecteur" { crate::machine::lecteur_d_ecran(valeur == "true") } else { Ok(()) }
            }
            Source::Champ(chemin, champ, modele) => {
                let texte = preference(chemin).filter(|t| ron::lire(t, champ).is_some());
                let texte = texte.unwrap_or_else(|| modele.to_owned());
                let changer =
                    |t: &str, champ, v: &str| ron::changer(t, champ, v).ok_or("fichier de COSMIC inattendu");
                let neuf = if self.id == "clavier" {
                    let (principale, variante) = disposition(valeur);
                    let variante = if variante == "intl" { "intl" } else { variante };
                    changer(&changer(&texte, "layout", principale)?, "variant", variante)?
                } else {
                    changer(&texte, champ, valeur)?
                };
                garder(chemin, &neuf)
            }
            Source::Duree(nom) => {
                let minutes: u32 = valeur.parse().map_err(|_| "un nombre de minutes")?;
                let texte = if minutes == 0 { "None".into() } else { format!("Some({})", minutes * 60_000) };
                garder(&format!("cosmic/com.system76.CosmicIdle/v1/{nom}"), &texte)
            }
            Source::Affichage => crate::ecran::ecrire(valeur),
        }
    }

    /// La valeur d'origine redevient celle du système : le fichier de la personne disparaît.
    pub(crate) fn retablir(&self) -> Result<(), String> {
        let chemin = match self.source {
            Source::Fichier(chemin) => configuration().join(chemin),
            Source::Duree(nom) => configuration().join("cosmic/com.system76.CosmicIdle/v1").join(nom),
            _ => return self.ecrire(self.origine),
        };
        match std::fs::remove_file(chemin) {
            Err(e) if e.kind() != std::io::ErrorKind::NotFound => Err(e.to_string()),
            _ if self.id == "lecteur" => crate::machine::lecteur_d_ecran(false),
            _ => Ok(()),
        }
    }
}

#[cfg(test)]
mod essais {
    use super::*;

    #[test]
    fn chaque_reglage_est_unique_et_nomme_dans_les_deux_langues() {
        let (fr, en) = (
            include_str!("../../../textes/fr/reglages.ftl"),
            include_str!("../../../textes/en/reglages.ftl"),
        );
        for (i, d) in CATALOGUE.iter().enumerate() {
            assert!(CATALOGUE.iter().skip(i + 1).all(|e| e.id != d.id), "{} en double", d.id);
            assert!(d.origine.is_empty() || d.permise(d.origine), "{} : origine refusée", d.id);
            let mut cles = vec![format!("r-{}", d.id), format!("m-{}", d.id)];
            if let Genre::Choix(valeurs) = d.genre {
                cles.extend(valeurs.iter().map(|v| crate::reglages::cle_valeur(d, v)));
            }
            for cle in cles {
                for textes in [fr, en] {
                    assert!(textes.contains(&format!("\n{cle} = ")), "{cle} manque");
                }
            }
        }
    }

    #[test]
    fn une_valeur_etrangere_est_refusee() {
        let nuit = definition("nuit-auto").expect("présent");
        assert!(nuit.ecrire("true; rm").is_err());
        assert!(definition("texte").expect("présent").ecrire("5000").is_err());
        assert!(definition("clavier").expect("présent").ecrire("fr\", x: \"").is_err());
        assert_eq!((disposition("ch-fr"), disposition("us")), (("ch", "fr"), ("us", "")));
    }
}

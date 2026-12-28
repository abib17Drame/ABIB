// SPDX-License-Identifier: GPL-3.0-or-later
//! Tous les réglages, chacun à un seul endroit (REG-001). Sans affichage.
use std::io::Write;
use std::os::unix::net::UnixStream;
use std::path::PathBuf;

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
    /// Un agencement du clavier, par son rang.
    Clavier(usize),
    /// Une durée de `cosmic-idle`, en minutes. 0 : jamais.
    Duree(&'static str),
    Affichage,
    /// L'heure de toute la machine.
    Fuseau,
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
const CLAVIER_ORIGINE: &str = "(rules: \"\", model: \"\", layout: \"fr\", variant: \"oss\", options: None, repeat_delay: 600, repeat_rate: 25)";
const PAVE: &str = "cosmic/com.system76.CosmicComp/v1/input_touchpad";
const PAVE_ORIGINE: &str = "(state: Enabled, click_method: Some(Clickfinger), disable_while_typing: Some(true), scroll_config: Some((method: None, natural_scroll: Some(true), scroll_button: None, scroll_factor: None)), tap_config: Some((enabled: true, button_map: Some(LeftRightMiddle), drag: true, drag_lock: false)))";
/// Un autre fuseau, posé ailleurs, se lit et se garde.
pub(crate) const FUSEAUX: &[&str] = &[
    "Africa/Dakar",
    "Africa/Abidjan",
    "Africa/Bamako",
    "Africa/Ouagadougou",
    "Africa/Lome",
    "Africa/Casablanca",
    "Africa/Algiers",
    "Africa/Tunis",
    "Africa/Niamey",
    "Africa/Porto-Novo",
    "Africa/Lagos",
    "Africa/Douala",
    "Africa/Kinshasa",
    "Africa/Cairo",
    "Africa/Nairobi",
    "Europe/London",
    "Europe/Paris",
    "Europe/Brussels",
    "Europe/Luxembourg",
    "Europe/Zurich",
    "Asia/Dubai",
    "Indian/Reunion",
    "America/Martinique",
    "America/Toronto",
    "America/New_York",
    "America/Chicago",
    "America/Denver",
    "America/Los_Angeles",
    "Etc/UTC",
];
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
        Genre::Choix(&["fr-oss", "us", "us-altgr-intl", "fr-bepo", "gb", "be", "ch-fr", "ca"]),
        "fr-oss",
        Source::Clavier(0),
    )),
    reglage(
        "clavier-second",
        Rubrique::Clavier,
        Genre::Choix(&["aucun", "fr-oss", "us", "us-altgr-intl", "fr-bepo", "gb", "be", "ch-fr", "ca"]),
        "aucun",
        Source::Clavier(1),
    ),
    reglage(
        "langue",
        Rubrique::Clavier,
        Genre::Choix(&["fr_FR.UTF-8", "en_US.UTF-8"]),
        "fr_FR.UTF-8",
        Source::Fichier("abib/langue"),
    ),
    reglage(
        "pays",
        Rubrique::Clavier,
        Genre::Choix(&["sn", "ci", "ml", "bf", "bj", "tg", "ne", "fr", "be", "lu", "ch", "ca", "gb", "us"]),
        "sn",
        Source::Fichier("abib/pays"),
    ),
    reglage("fuseau", Rubrique::Clavier, Genre::Choix(FUSEAUX), "", Source::Fuseau),
    reglage(
        "repetition",
        Rubrique::Clavier,
        Genre::Choix(&["300", "600", "1000"]),
        "600",
        Source::Champ(CLAVIER, "repeat_delay", CLAVIER_ORIGINE),
    ),
    reglage(
        "clavier-ecran",
        Rubrique::Clavier,
        Genre::Choix(&["tactile", "toujours", "jamais"]),
        "tactile",
        Source::Fichier("abib/clavier-ecran"),
    ),
    reglage(
        "saisie-complexe",
        Rubrique::Clavier,
        Genre::Choix(&["aucune", "japonais", "chinois"]),
        "aucune",
        Source::Fichier("abib/saisie-complexe"),
    ),
    reglage(
        "copies",
        Rubrique::Clavier,
        Genre::Bascule,
        "false",
        Source::Fichier("abib/historique-presse-papiers"),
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
    // La Barre lit ce fichier avant chaque explication (ACC-006).
    reglage("explications", Rubrique::Avis, Genre::Bascule, "true", Source::Fichier("abib/explications")),
    reglage("nuit", Rubrique::Apparence, Genre::Bascule, "false", Source::Machine(Reglage::Nuit)),
    reglage(
        "nuit-auto",
        Rubrique::Apparence,
        Genre::Bascule,
        "false",
        Source::Fichier("cosmic/com.system76.CosmicTheme.Mode/v1/auto_switch"),
    ),
    // Les noms viennent d'`abib-jetons` : `chaque_ambiance_et_chaque_couleur_se_choisit` les compare.
    reglage(
        "ambiance",
        Rubrique::Apparence,
        Genre::Choix(&["abib", "huile", "nacre", "braise", "abysse", "mercure", "sahel"]),
        "abib",
        Source::Fichier("abib/ambiance"),
    ),
    reglage(
        "couleur",
        Rubrique::Apparence,
        Genre::Choix(&["soufre", "orange", "vert", "turquoise", "rose", "lilas", "zinc"]),
        "soufre",
        Source::Fichier("abib/couleur"),
    ),
    // « Moins de mouvement », dans Accessibilité, passe avant ce choix (GOU-011).
    reglage(
        "mouvement",
        Rubrique::Apparence,
        Genre::Choix(&["normal", "vivant"]),
        "normal",
        Source::Fichier("abib/mouvement"),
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
/// Le QWERTY anglais n'a pas d'accents. Alt droite y devient la touche de composition (SAI-001).
const COMPOSITION: &str = "compose:ralt";

/// Les agencements de la personne, dans l'ordre de `Super+Espace`. Écrits ici `fr-oss`, chez COSMIC `fr` et `oss`.
fn agencements(texte: &str) -> Option<Vec<String>> {
    let (noms, variantes) = (ron::lire(texte, "layout")?, ron::lire(texte, "variant")?);
    let mut variantes = variantes.split(',').map(str::trim);
    let un = |nom: &str| match variantes.next().unwrap_or("") {
        "" => nom.trim().to_owned(),
        variante => format!("{}-{variante}", nom.trim()),
    };
    Some(noms.split(',').map(un).collect())
}

fn poser_agencement(texte: &str, rang: usize, valeur: &str) -> Option<String> {
    let mut tous = agencements(texte)?;
    if tous.first().is_none_or(String::is_empty) {
        tous = vec!["fr-oss".into()];
    }
    let ancien = tous.get(rang).cloned();
    match tous.get_mut(rang) {
        Some(_) if valeur == "aucun" => tous.truncate(rang),
        Some(place) => {
            valeur.clone_into(place);
            // Celui qu'on choisit était l'autre : ils échangent leurs places, aucun ne se perd (REG-004).
            let autre = tous.iter().enumerate().position(|(i, v)| i != rang && v == valeur);
            if let Some((place, ancien)) = autre.and_then(|i| tous.get_mut(i)).zip(ancien) {
                *place = ancien;
            }
        }
        None if valeur == "aucun" => {}
        None => tous.push(valeur.to_owned()),
    }
    // Deux fois le même : `Super+Espace` ne ferait rien.
    tous.dedup();
    let (noms, variantes): (Vec<_>, Vec<_>) = tous.iter().map(|v| disposition(v)).unzip();
    // Les autres options choisies par la personne restent.
    let options = ron::lire(texte, "options").filter(|o| o != "None").unwrap_or_default();
    let mut options: Vec<&str> = options.split(',').filter(|o| !o.is_empty() && *o != COMPOSITION).collect();
    if tous.first().is_some_and(|v| v == "us") {
        options.push(COMPOSITION);
    }
    let texte = ron::changer(texte, "layout", &noms.join(","))?;
    let texte = ron::changer(&texte, "variant", &variantes.join(","))?;
    match (options.join(","), ron::lire(&texte, "options")) {
        (neuves, None) if neuves.is_empty() => Some(texte),
        (neuves, Some(lues)) if neuves.is_empty() && lues == "None" => Some(texte),
        (neuves, Some(lues)) if lues == "None" => ron::changer(&texte, "options", &format!("\"{neuves}\"")),
        (neuves, _) => ron::changer(&texte, "options", &neuves),
    }
}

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
                v
            }
            Source::Clavier(rang) => {
                let Some(texte) = preference(CLAVIER) else { return origine(false) };
                let Some(tous) = agencements(&texte) else { return origine(true) };
                // Une disposition choisie ailleurs reste vraie, même hors de notre liste.
                let lue = tous.into_iter().nth(rang).filter(|v| !v.is_empty());
                return lue.map_or_else(|| origine(false), |brute| Some(Valeur { brute, abimee: false }));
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
            // Un fuseau hors de notre liste reste vrai.
            Source::Fuseau => return Some(Valeur { brute: crate::machine::fuseau(), abimee: false }),
        };
        if self.permise(&lue) {
            return Some(Valeur { brute: lue, abimee: false });
        }
        if self.origine.is_empty() { None } else { origine(true) }
    }

    pub(crate) fn ecrire(&self, valeur: &str) -> Result<(), String> {
        let connue = self.permise(valeur)
            || matches!(self.source, Source::Clavier(_))
                && valeur.chars().all(|c| c.is_ascii_alphanumeric() || c == '-');
        if !connue {
            return Err(format!("{} : valeur refusée", self.id));
        }
        let garder = |chemin: &str, texte: &str| poser(chemin, texte).map_err(|e| e.to_string());
        match self.source {
            Source::Machine(r) => {
                let issue = r.ecrire(valeur);
                self.prevenir_la_barre();
                issue
            }
            Source::Fichier(chemin) => {
                garder(chemin, valeur)?;
                self.prevenir_la_barre();
                if self.id == "lecteur" { crate::machine::lecteur_d_ecran(valeur == "true") } else { Ok(()) }
            }
            Source::Champ(chemin, champ, modele) => {
                let texte = preference(chemin).filter(|t| ron::lire(t, champ).is_some());
                let texte = texte.unwrap_or_else(|| modele.to_owned());
                garder(chemin, &ron::changer(&texte, champ, valeur).ok_or("fichier de COSMIC inattendu")?)
            }
            Source::Clavier(rang) => {
                let texte = preference(CLAVIER).filter(|t| agencements(t).is_some());
                let texte = texte.unwrap_or_else(|| CLAVIER_ORIGINE.to_owned());
                garder(CLAVIER, &poser_agencement(&texte, rang, valeur).ok_or("fichier de COSMIC inattendu")?)
            }
            Source::Duree(nom) => {
                let minutes: u32 = valeur.parse().map_err(|e| format!("un nombre de minutes : {e}"))?;
                let texte = if minutes == 0 { "None".into() } else { format!("Some({})", minutes * 60_000) };
                garder(&format!("cosmic/com.system76.CosmicIdle/v1/{nom}"), &texte)
            }
            Source::Affichage => crate::ecran::ecrire(valeur),
            Source::Fuseau => crate::machine::poser_fuseau(valeur),
        }
    }

    /// Elle porte le même texte et le même contraste que les fenêtres (A11-004, A11-005). Absente, elle les lira au départ.
    fn prevenir_la_barre(&self) {
        if ["texte", "contraste", "calme", "ambiance", "couleur", "mouvement"].contains(&self.id)
            && let Some(dossier) = std::env::var_os("XDG_RUNTIME_DIR")
        {
            #[expect(
                clippy::let_underscore_must_use,
                reason = "Barre fermée : elle lira le réglage en s'ouvrant"
            )]
            let _ = UnixStream::connect(PathBuf::from(dossier).join("abib-barre.sock"))
                .and_then(|mut prise| prise.write_all(b"apparence\n"));
        }
    }

    /// Ce qu'il faut garder avant un essai. Pour le clavier, la liste entière : l'essai du premier déplace le second.
    pub(crate) fn garder_avant(&self) -> Option<String> {
        let clavier = matches!(self.source, Source::Clavier(_));
        clavier.then(|| preference(CLAVIER).unwrap_or_else(|| CLAVIER_ORIGINE.to_owned()))
    }

    /// L'état d'avant l'essai, entier quand il a été gardé.
    pub(crate) fn revenir(&self, valeur: &str, entier: Option<&str>) -> Result<(), String> {
        match entier {
            Some(texte) => poser(CLAVIER, texte).map_err(|e| e.to_string()),
            None => self.ecrire(valeur),
        }
    }

    /// La valeur d'origine redevient celle du système : le fichier de la personne disparaît.
    pub(crate) fn retablir(&self) -> Result<(), String> {
        let chemin = match self.source {
            Source::Fichier(chemin) => configuration().join(chemin),
            Source::Duree(nom) => configuration().join("cosmic/com.system76.CosmicIdle/v1").join(nom),
            _ => return self.ecrire(self.origine),
        };
        let issue = std::fs::remove_file(chemin);
        self.prevenir_la_barre();
        match issue {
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
        let mut texte = CLAVIER_ORIGINE.to_owned();
        let mut suite = |rang, valeur: &str, voulu: &[&str], options: &str| {
            texte = poser_agencement(&texte, rang, valeur).expect("lisible");
            assert_eq!(agencements(&texte).expect("lisible"), voulu);
            assert_eq!(ron::lire(&texte, "options").expect("présent"), options, "{texte}");
        };
        suite(1, "us-altgr-intl", &["fr-oss", "us-altgr-intl"], "None");
        suite(0, "us", &["us", "us-altgr-intl"], "compose:ralt");
        suite(1, "aucun", &["us"], "compose:ralt");
        suite(0, "ca", &["ca"], "");
        suite(1, "ca", &["ca"], "");
        // REG-004 : essayer le second en premier ne perd rien, et revenir remet tout.
        suite(0, "fr-oss", &["fr-oss"], "");
        suite(1, "us", &["fr-oss", "us"], "");
        suite(0, "us", &["us", "fr-oss"], "compose:ralt");
        suite(0, "fr-oss", &["fr-oss", "us"], "");
        // Un troisième clavier réglé dans COSMIC reste.
        texte = ron::changer(&texte, "layout", "fr,us,de").expect("lisible");
        texte = ron::changer(&texte, "variant", "oss,,").expect("lisible");
        texte = poser_agencement(&texte, 1, "gb").expect("lisible");
        assert_eq!(agencements(&texte).expect("lisible"), ["fr-oss", "gb", "de"]);
        let sienne = CLAVIER_ORIGINE.replace("None", "Some(\"caps:swapescape\")");
        let sienne = poser_agencement(&sienne, 0, "us").expect("lisible");
        assert!(sienne.contains("options: Some(\"caps:swapescape,compose:ralt\")"), "{sienne}");
    }

    /// GOU-008, GOU-010 : tout ce que le moteur sait peindre se choisit, et ni le bleu ni le rouge n'y sont.
    #[test]
    fn gou_s6_chaque_ambiance_et_chaque_couleur_se_choisit() {
        let valeurs = |id: &str| match definition(id).expect("présent").genre {
            Genre::Choix(v) => v.to_vec(),
            _ => Vec::new(),
        };
        let ambiances: Vec<_> = abib_jetons::Matiere::TOUTES.iter().map(|m| m.nom()).collect();
        let couleurs: Vec<_> = abib_jetons::Teinte::TOUTES.iter().map(|t| t.nom()).collect();
        assert_eq!((valeurs("ambiance"), valeurs("couleur")), (ambiances, couleurs));
        assert_eq!(definition("ambiance").expect("présent").origine, abib_jetons::Matiere::default().nom());
        assert_eq!(definition("couleur").expect("présent").origine, abib_jetons::Teinte::default().nom());
    }
}

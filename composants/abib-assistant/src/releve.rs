// SPDX-License-Identifier: GPL-3.0-or-later
//! Lire les mesures. Une mesure impossible à prendre reste absente : on ne devine pas.
use std::collections::BTreeSet;

use abib_machine::Outil;

use crate::domaine::{Mesures, Valeur, meminfo, pression, temps};

/// La machine, ou son imitation dans les essais.
pub(crate) trait Monde {
    fn fichier(&self, chemin: &str) -> Option<String>;
    /// Les noms d'un dossier.
    fn dossier(&self, chemin: &str) -> Vec<String>;
    /// La sortie d'un outil de la liste fermée, s'il répond.
    fn outil(&self, nom: Outil, arguments: &[&str]) -> Option<String>;
    /// Octets libres et totaux du disque des documents.
    fn place(&self) -> Option<(f64, f64)>;
    /// Octets d'un dossier du compte.
    fn poids(&self, relatif: &str) -> Option<f64>;
    fn existe(&self, chemin: &str) -> bool;
    /// Entre deux lectures d'un compteur.
    fn patienter(&self);
    /// Le nom montré d'une application.
    fn nom(&self, application: &str) -> String;
    fn session(&self) -> Session;
}

/// Où sont les applications et les marques de cette session.
#[derive(Clone, Debug, Default)]
pub(crate) struct Session {
    /// Chemin de `app.slice` sous `/sys/fs/cgroup`.
    pub(crate) applications: String,
    /// `/run/user/<uid>`
    pub(crate) passage: String,
    pub(crate) langue: String,
}

pub(crate) struct Releve<'a, M> {
    monde: &'a M,
    faits: BTreeSet<&'static str>,
    pub(crate) lues: Mesures,
}

fn part(a: f64, b: f64) -> f64 {
    if b > 0.0 { (a / b * 100.0).clamp(0.0, 100.0) } else { 0.0 }
}

fn plus_grand(a: Option<f64>, b: Option<f64>) -> Option<f64> {
    a.zip(b).map(|(a, b)| a.max(b)).or(a).or(b)
}

fn nombre(texte: Option<String>) -> Option<f64> {
    texte?.trim().parse().ok()
}

/// La valeur d'une propriété rendue par `busctl get-property` : `s "x"`, `b true`, `u 3`.
fn propriete(texte: &str) -> Option<String> {
    let (_, valeur) = texte.trim().split_once(' ')?;
    let valeur = valeur.trim().trim_matches('"');
    (!valeur.is_empty()).then(|| valeur.to_owned())
}

impl<'a, M: Monde> Releve<'a, M> {
    pub(crate) fn nouveau(monde: &'a M) -> Self {
        Self { monde, faits: BTreeSet::new(), lues: Mesures::new() }
    }

    fn noter(&mut self, nom: &str, valeur: Option<f64>) {
        if let Some(v) = valeur {
            self.lues.insert(nom.into(), Valeur::Nombre(v));
        }
    }

    fn dire(&mut self, nom: &str, valeur: Option<String>) {
        if let Some(v) = valeur.map(|v| v.trim().to_owned()).filter(|v| !v.is_empty()) {
            self.lues.insert(nom.into(), Valeur::Mot(v));
        }
    }

    fn oui(&mut self, nom: &str, vrai: Option<bool>) {
        if let Some(v) = vrai {
            self.lues.insert(nom.into(), Valeur::oui_non(v));
        }
    }

    /// La question a échoué : ni présent, ni absent.
    fn douter(&mut self, nom: &str) {
        self.lues.insert(nom.into(), Valeur::Inconnue);
    }

    fn bus(&self, args: &[&str]) -> Option<String> {
        let mut tout = vec!["--timeout=3", "get-property"];
        tout.extend(args);
        propriete(&self.monde.outil(Outil::Busctl, &tout)?)
    }

    pub(crate) fn demander(&mut self, nom: &str) {
        let (groupe, geste): (&'static str, fn(&mut Self)) = match nom {
            "memoire-libre" | "attente-disque" => ("memoire", Self::memoire),
            n if n == "processeur" || n.starts_with("premier-") => ("applications", Self::applications),
            "temperature" | "ventilateur" => ("chaleur", Self::chaleur),
            "place-libre" | "place-octets" => ("place", Self::place),
            "corbeille" | "telechargements" | "caches" | "points" => ("dossiers", Self::dossiers),
            n if n.starts_with("disque-") => ("disque", Self::disque),
            n if n.starts_with("batterie-") || n == "consommation" || n == "secteur" => {
                ("energie", Self::energie)
            }
            "profil" => ("profil", Self::profil),
            "lumiere" => ("lumiere", Self::lumiere),
            "capot" => ("capot", Self::capot),
            "adresse" | "passerelle" | "noms" | "connectivite" | "reseau-connexion" => {
                ("internet", Self::internet)
            }
            n if n.starts_with("wifi-") || n.starts_with("reseau-") => ("wifi", Self::wifi),
            n if n.starts_with("son-") || n == "volume" || n.starts_with("micro") => ("son", Self::son),
            "tout-coupe" | "coupures" => ("coupures", Self::coupures),
            n if n.starts_with("casque") || n == "bluetooth-allume" => ("bluetooth", Self::bluetooth),
            n if n.starts_with("imprimante") || n == "travaux" => ("impression", Self::impression),
            n if n.starts_with("ecrans-") => ("ecrans", Self::ecrans),
            n if n.starts_with("camera") => ("camera", Self::camera),
            "arrets" | "arret-nom" | "memoire-tuees" => ("arrets", Self::arrets),
            n if n.starts_with("maj-") => ("maj", Self::maj),
            n if n.starts_with("veille-") => ("veille", Self::veille),
            n if n.starts_with("heure-") || n == "horloge-annee" || n == "fuseau" => ("heure", Self::heure),
            n if n.starts_with("clavier-") || n == "majuscules" || n == "touches-collantes" => {
                ("clavier", Self::clavier)
            }
            _ => return,
        };
        if self.faits.insert(groupe) {
            geste(self);
        }
    }

    fn memoire(&mut self) {
        let infos = self.monde.fichier("/proc/meminfo").unwrap_or_default();
        let libre = meminfo(&infos, "MemAvailable").zip(meminfo(&infos, "MemTotal")).map(|(l, t)| part(l, t));
        self.noter("memoire-libre", libre);
        let attente = self.monde.fichier("/proc/pressure/io").and_then(|t| pression(&t));
        self.noter("attente-disque", attente);
    }

    /// Les unités des applications ouvertes, avec leur chemin.
    fn unites(&self) -> Vec<(String, String)> {
        let racine = format!("/sys/fs/cgroup{}", self.monde.session().applications);
        let mut unites = Vec::new();
        for nom in self.monde.dossier(&racine).into_iter().filter(|n| n.starts_with("app-")) {
            let chemin = format!("{racine}/{nom}");
            if nom.ends_with(".slice") {
                let dedans = self.monde.dossier(&chemin).into_iter().filter(|n| n.starts_with("app-"));
                unites.extend(dedans.map(|n| (n.clone(), format!("{chemin}/{n}"))));
            } else {
                unites.push((nom, chemin));
            }
        }
        unites
    }

    fn applications(&mut self) {
        let unites = self.unites();
        let travail = |m: &M, chemin: &str| {
            let texte = m.fichier(&format!("{chemin}/cpu.stat"))?;
            texte.lines().find_map(|l| l.strip_prefix("usage_usec "))?.parse::<f64>().ok()
        };
        let lire = |m: &M| {
            let parts: Vec<Option<f64>> = unites.iter().map(|(_, c)| travail(m, c)).collect();
            (m.fichier("/proc/stat").as_deref().and_then(temps), parts)
        };
        let (avant, travaux_avant) = lire(self.monde);
        self.monde.patienter();
        let (apres, travaux_apres) = lire(self.monde);
        let mut ecart = 0.0;
        if let (Some((o1, t1)), Some((o2, t2))) = (avant, apres) {
            ecart = t2 - t1;
            self.noter("processeur", (ecart > 0.0).then(|| part(o2 - o1, ecart)));
        }
        // `/proc/stat` compte en centièmes de seconde, tous cœurs réunis.
        let occupe = |i: usize| {
            let (a, b) = (travaux_avant.get(i).copied().flatten()?, travaux_apres.get(i).copied().flatten()?);
            (ecart > 0.0).then(|| part((b - a) / 10_000.0, ecart))
        };
        let memoire = |c: &str| nombre(self.monde.fichier(&format!("{c}/memory.current")));
        let premier = |valeurs: Vec<Option<f64>>| {
            let connues = valeurs.into_iter().enumerate().filter_map(|(i, v)| Some((i, v?)));
            connues.max_by(|a, b| a.1.total_cmp(&b.1)).filter(|(_, v)| *v > 0.0)
        };
        let par_travail = premier((0..unites.len()).map(occupe).collect());
        let par_memoire = premier(unites.iter().map(|(_, c)| memoire(c)).collect());
        for (nom, premier) in [("premier-processeur", par_travail), ("premier-memoire", par_memoire)] {
            let Some((rang, valeur)) = premier else {
                // Des applications, et aucune n'y est pour rien : c'est une mesure, pas une absence.
                self.noter(nom, (!unites.is_empty()).then_some(0.0));
                continue;
            };
            let Some((unite, _)) = unites.get(rang) else { continue };
            let Some(id) = abib_machine::application_de(unite) else { continue };
            self.noter(nom, Some(valeur));
            self.dire(&format!("{nom}-unite"), Some(unite.clone()));
            self.dire(&format!("{nom}-nom"), Some(self.monde.nom(&id)));
        }
        let infos = self.monde.fichier("/proc/meminfo").unwrap_or_default();
        let totale = meminfo(&infos, "MemTotal").map(|ko| ko * 1024.0);
        self.noter("premier-memoire-part", par_memoire.zip(totale).map(|((_, v), t)| part(v, t)));
    }

    fn chaleur(&mut self) {
        let mut plus_chaud: Option<f64> = None;
        for zone in self.monde.dossier("/sys/class/thermal").iter().filter(|z| z.starts_with("thermal_zone"))
        {
            let lue =
                nombre(self.monde.fichier(&format!("/sys/class/thermal/{zone}/temp"))).map(|t| t / 1000.0);
            // Un capteur débranché rend 0 ou une valeur absurde.
            plus_chaud = plus_grand(plus_chaud, lue.filter(|t| (10.0..130.0).contains(t)));
        }
        self.noter("temperature", plus_chaud);
        let mut tours: Option<f64> = None;
        for puce in self.monde.dossier("/sys/class/hwmon") {
            tours =
                plus_grand(tours, nombre(self.monde.fichier(&format!("/sys/class/hwmon/{puce}/fan1_input"))));
        }
        self.noter("ventilateur", tours);
    }

    fn place(&mut self) {
        let place = self.monde.place();
        self.noter("place-libre", place.map(|(l, t)| part(l, t)));
        self.noter("place-octets", place.map(|(l, _)| l));
    }

    fn dossiers(&mut self) {
        let lieux = [
            ("corbeille", ".local/share/Trash"),
            ("telechargements", "Téléchargements"),
            ("telechargements", "Downloads"),
            ("caches", ".cache"),
        ];
        for (nom, lieu) in lieux {
            let lu = self.monde.poids(lieu);
            if self.lues.get(nom) == Some(&Valeur::Inconnue) {
                continue;
            }
            // Un seul des deux dossiers de téléchargement existe, selon la langue.
            let deja = match self.lues.get(nom) {
                Some(Valeur::Nombre(v)) => Some(*v),
                _ => None,
            };
            // L'un vide et l'autre illisible ne font pas « vide ».
            if lu.is_none() && deja.is_none_or(|d| d <= 0.0) {
                self.douter(nom);
                continue;
            }
            self.noter(nom, plus_grand(deja, lu));
        }
        let points = self.bus(&["--user", "sn.abib.Fil1", "/sn/abib/Fil1", "sn.abib.Fil1", "Poids"]);
        self.noter("points", nombre(points).filter(|p| *p >= 0.0));
    }

    fn disque(&mut self) {
        let service = "org.freedesktop.UDisks2";
        let arbre =
            self.monde.outil(Outil::Busctl, &["--timeout=5", "--list", "tree", service]).unwrap_or_default();
        let (mut alerte, mut usure) = (None, None::<f64>);
        for lecteur in
            arbre.lines().map(str::trim).filter(|l| l.starts_with("/org/freedesktop/UDisks2/drives/"))
        {
            let ata = self.bus(&[service, lecteur, "org.freedesktop.UDisks2.Drive.Ata", "SmartFailing"]);
            let nvme = self.bus(&[
                service,
                lecteur,
                "org.freedesktop.UDisks2.NVMe.Controller",
                "SmartCriticalWarning",
            ]);
            // SATA rend « b true », NVMe un tableau de mots, vide quand tout va bien : « as 0 ».
            if let Some(v) = ata.map(|v| v == "true").or_else(|| nvme.map(|v| !v.starts_with('0'))) {
                alerte = Some(alerte.unwrap_or(false) || v);
            }
            let attributs = [
                "--timeout=5",
                "call",
                service,
                lecteur,
                "org.freedesktop.UDisks2.NVMe.Controller",
                "SmartGetAttributes",
                "a{sv}",
                "0",
            ];
            let lus = self.monde.outil(Outil::Busctl, &attributs).unwrap_or_default();
            let usee = lus
                .split_once("\"percent_used\" y ")
                .and_then(|(_, s)| s.split_whitespace().next()?.parse().ok());
            usure = plus_grand(usure, usee);
        }
        self.oui("disque-alerte", alerte);
        self.noter("disque-usure", usure);
        let mut erreurs = None;
        for volume in self.monde.dossier("/sys/fs/btrfs") {
            for n in self.monde.dossier(&format!("/sys/fs/btrfs/{volume}/devinfo")) {
                let Some(texte) =
                    self.monde.fichier(&format!("/sys/fs/btrfs/{volume}/devinfo/{n}/error_stats"))
                else {
                    continue;
                };
                let somme: f64 =
                    texte.lines().filter_map(|l| l.split_whitespace().nth(1)?.parse::<f64>().ok()).sum();
                erreurs = Some(erreurs.unwrap_or(0.0) + somme);
            }
        }
        self.noter("disque-erreurs", erreurs);
    }

    fn energie(&mut self) {
        let racine = "/sys/class/power_supply";
        let mut secteur = None;
        for nom in self.monde.dossier(racine) {
            let lire =
                |f: &str| self.monde.fichier(&format!("{racine}/{nom}/{f}")).map(|t| t.trim().to_owned());
            let genre = lire("type").unwrap_or_default();
            if genre == "Mains" {
                secteur = Some(secteur.unwrap_or(false) || lire("online").as_deref() == Some("1"));
            }
            // La batterie d'une souris n'est pas celle de la machine.
            if genre != "Battery" || lire("scope").as_deref() == Some("Device") {
                continue;
            }
            let plein = nombre(lire("energy_full")).or_else(|| nombre(lire("charge_full")));
            let neuf = nombre(lire("energy_full_design")).or_else(|| nombre(lire("charge_full_design")));
            let (niveau, charge) = (nombre(lire("capacity")), lire("status"));
            let courant =
                nombre(lire("current_now")).zip(nombre(lire("voltage_now"))).map(|(i, u)| i * u / 1e12);
            let puissance = nombre(lire("power_now")).map(|p| p / 1e6).or(courant);
            self.noter("batterie-sante", plein.zip(neuf).map(|(p, n)| part(p, n)));
            self.noter("batterie-niveau", niveau);
            if charge.as_deref() == Some("Discharging") {
                self.noter("consommation", puissance);
            }
            self.dire("batterie-charge", charge);
        }
        self.oui("secteur", secteur);
    }

    fn profil(&mut self) {
        let nom = "net.hadess.PowerProfiles";
        self.dire("profil", self.bus(&[nom, "/net/hadess/PowerProfiles", nom, "ActiveProfile"]));
    }

    fn lumiere(&mut self) {
        let racine = "/sys/class/backlight";
        let Some(nom) = self.monde.dossier(racine).into_iter().next() else { return };
        let lire = |f: &str| nombre(self.monde.fichier(&format!("{racine}/{nom}/{f}")));
        self.noter("lumiere", lire("brightness").zip(lire("max_brightness")).map(|(v, m)| part(v, m)));
    }

    fn capot(&mut self) {
        let nom = "org.freedesktop.login1";
        let ferme =
            self.bus(&[nom, "/org/freedesktop/login1", "org.freedesktop.login1.Manager", "LidClosed"]);
        self.oui("capot", ferme.map(|v| v == "true"));
    }

    fn wifi(&mut self) {
        let materiel = self.monde.outil(Outil::Nmcli, &["-t", "-f", "TYPE,STATE", "device"]);
        let Some(materiel) = materiel else { return self.douter("reseau-nom") };
        let carte = materiel.lines().any(|l| l.starts_with("wifi:"));
        self.oui("wifi-carte", Some(carte));
        // Laissé par les Réglages au dernier essai raté, retiré dès qu'une connexion réussit.
        let refus = self.monde.fichier(&format!("{}/abib-wifi-rate", self.monde.session().passage));
        self.oui("wifi-refus", refus.map(|r| r.trim() == "wifi-rate-passe"));
        let relie = materiel.lines().any(|l| l.ends_with(":connected"));
        self.dire("reseau-etat", Some(if relie { "connected" } else { "disconnected" }.into()));
        let actives =
            self.monde.outil(Outil::Nmcli, &["-t", "-f", "TYPE,NAME", "connection", "show", "--active"]);
        let actif = actives.as_deref().and_then(|t| {
            t.lines().find_map(|l| l.split_once("-wireless:").or_else(|| l.split_once("-ethernet:")))
        });
        self.dire("reseau-nom", actif.map(|(_, nom)| nom.replace("\\:", ":")));
        if actives.is_none() {
            self.douter("reseau-nom");
        }
        if !carte {
            return;
        }
        let mut bloque = false;
        for r in self.monde.dossier("/sys/class/rfkill") {
            let lire = |f: &str| {
                self.monde.fichier(&format!("/sys/class/rfkill/{r}/{f}")).map(|t| t.trim().to_owned())
            };
            bloque |= lire("type").as_deref() == Some("wlan") && lire("hard").as_deref() == Some("1");
        }
        self.oui("wifi-bloque", Some(bloque));
        let radio = self.monde.outil(Outil::Nmcli, &["radio", "wifi"]);
        let allume = radio.map(|r| r.trim() == "enabled");
        self.oui("wifi-allume", allume);
        if allume != Some(true) {
            return;
        }
        let liste =
            self.monde.outil(Outil::Nmcli, &["-t", "-f", "ACTIVE,SIGNAL,FREQ", "device", "wifi", "list"]);
        let Some(liste) = liste else { return };
        self.noter(
            "wifi-reseaux",
            u32::try_from(liste.lines().filter(|l| !l.is_empty()).count()).ok().map(f64::from),
        );
        if let Some(actif) = liste.lines().find_map(|l| l.strip_prefix("yes:")) {
            let (signal, bande) = actif.split_once(':').unwrap_or((actif, ""));
            self.noter("wifi-signal", signal.parse().ok());
            self.noter("wifi-bande", bande.split(' ').next().and_then(|b| b.parse().ok()));
        }
    }

    /// L'identifiant et la carte de chaque connexion filaire ou sans fil. Aucune ne se lit : toutes les cartes ensemble.
    fn liens(&self) -> Vec<(String, String)> {
        let actives = self
            .monde
            .outil(Outil::Nmcli, &["-t", "-f", "UUID,TYPE,DEVICE", "connection", "show", "--active"]);
        let lien = |l: &str| {
            let mut mots = l.split(':');
            let (uuid, genre, carte) = (mots.next()?, mots.next()?, mots.next()?);
            let vrai = genre.ends_with("-wireless") || genre.ends_with("-ethernet");
            (vrai && !carte.is_empty()).then(|| (uuid.to_owned(), carte.to_owned()))
        };
        let liens: Vec<_> = actives.as_deref().unwrap_or_default().lines().filter_map(lien).collect();
        if liens.is_empty() { vec![Default::default()] } else { liens }
    }

    /// Adresse, passerelle, noms, internet : la première étape qui manque explique les suivantes (RES-005).
    fn internet(&mut self) {
        let nm = "org.freedesktop.NetworkManager";
        let etat = self.monde.outil(Outil::Nmcli, &["networking", "connectivity", "check"]);
        self.dire("connectivite", etat);
        let mut passerelle = false;
        // Celle qui n'a pas d'adresse, et celle dont la passerelle se tait.
        let (mut nue, mut sourde) = (None, None);
        let mut adresse = None;
        let liens = self.liens();
        for (connexion, carte) in &liens {
            let lire = |champ: &str| {
                let mots = ["-t", "-g", champ, "device", "show", carte];
                // Sans carte connue, la question porte sur toutes.
                self.monde.outil(Outil::Nmcli, mots.get(..if carte.is_empty() { 5 } else { 6 })?)
            };
            let Some(adresses) = lire("IP4.ADDRESS,IP6.ADDRESS") else {
                self.douter("adresse");
                continue;
            };
            // 169.254 : la machine s'est donné une adresse seule, faute de réponse.
            let bonnes = |a: &&str| {
                let seules = ["127.", "169.254.", "::1", "fe80", "fe80\\"];
                !a.is_empty() && !seules.iter().any(|p| a.starts_with(p))
            };
            let bonne = adresses.lines().map(str::trim).find(bonnes).map(str::to_owned);
            let routes = lire("IP4.GATEWAY").unwrap_or_default();
            let voisine = routes.lines().map(str::trim).find(|l| l.contains('.'));
            let tue = voisine.is_some_and(|p| {
                let voisins = self.monde.fichier("/proc/net/arp").unwrap_or_default();
                let ligne = voisins.lines().find(|l| l.split_whitespace().next() == Some(p));
                // 0x0 : la passerelle n'a pas répondu à la question « qui es-tu ».
                ligne.is_some_and(|l| l.split_whitespace().nth(2) == Some("0x0"))
            });
            passerelle |= voisine.is_some();
            if tue {
                sourde.get_or_insert_with(|| connexion.clone());
            } else if bonne.is_none() {
                nue.get_or_insert_with(|| connexion.clone());
            }
            adresse = adresse.or(bonne);
        }
        if adresse.is_some() {
            self.lues.remove("adresse");
            self.dire("adresse", adresse);
        }
        let muette = sourde.is_some();
        // C'est elle que l'on relancera, et aucune autre.
        self.dire("reseau-connexion", sourde.or(nue));
        if passerelle {
            self.dire("passerelle", Some(if muette { "muette" } else { "répond" }.into()));
        }
        // Le nom que NetworkManager demande déjà pour savoir s'il y a internet : aucune destination de plus.
        let page = self.bus(&[nm, "/org/freedesktop/NetworkManager", nm, "ConnectivityCheckUri"]);
        let hote = page.as_deref().and_then(|u| u.split("//").nth(1)?.split(['/', ':']).next());
        if let Some(hote) = hote.filter(|_| passerelle) {
            let r = "org.freedesktop.resolve1";
            let demande = [
                "--timeout=5",
                "call",
                r,
                "/org/freedesktop/resolve1",
                "org.freedesktop.resolve1.Manager",
                "ResolveHostname",
                "isit",
                "0",
                hote,
                "0",
                "0",
            ];
            let repond = self.monde.outil(Outil::Busctl, &demande).is_some();
            self.dire("noms", Some(if repond { "répondent" } else { "muets" }.into()));
        }
    }

    fn son(&mut self) {
        let etat = |u: &str| self.monde.outil(Outil::Systemctl, &["--user", "show", "-P", "ActiveState", u]);
        let service = etat("wireplumber.service");
        self.dire("son-service", service);
        for (noeud, nom, muet, volume) in [
            ("@DEFAULT_AUDIO_SINK@", "son-sortie", "son-muet", "volume"),
            ("@DEFAULT_AUDIO_SOURCE@", "micro", "micro-muet", "micro-volume"),
        ] {
            // « Volume: 0.40 [MUTED] »
            let Some(lu) = self.monde.outil(Outil::Wpctl, &["get-volume", noeud]) else {
                // L'outil répond à autre chose : c'est bien l'appareil qui manque.
                if self.monde.outil(Outil::Wpctl, &["status"]).is_none() {
                    self.douter(nom);
                }
                continue;
            };
            self.oui(muet, Some(lu.contains("[MUTED]")));
            self.noter(
                volume,
                lu.split_whitespace().nth(1).and_then(|v| v.parse::<f64>().ok()).map(|v| (v * 100.0).round()),
            );
            let Some(fiche) = self.monde.outil(Outil::Wpctl, &["inspect", noeud]) else {
                self.douter(nom);
                continue;
            };
            let montre = fiche.lines().find_map(|l| l.split_once("node.description = "));
            // PipeWire crée une fausse sortie quand il n'y en a pas de vraie.
            let vrai = montre.map(|(_, n)| n.trim_matches('"').to_owned()).filter(|n| n != "Dummy Output");
            self.dire(nom, vrai);
        }
    }

    fn coupures(&mut self) {
        let passage = self.monde.session().passage;
        self.oui("tout-coupe", Some(self.monde.existe(&format!("{passage}/abib-tout-coupe"))));
        let nom = "sn.abib.Temoin1";
        let etat = self.monde.outil(
            Outil::Busctl,
            &["--json=short", "--timeout=3", "call", nom, "/sn/abib/Temoin1", nom, "Etat"],
        );
        let coupees = etat.and_then(|t| serde_json::from_str::<serde_json::Value>(&t).ok()).and_then(|v| {
            let lignes = v.get("data")?.get(0)?.as_array()?.clone();
            u32::try_from(
                lignes.iter().filter(|l| l.get(4).and_then(serde_json::Value::as_bool) == Some(true)).count(),
            )
            .ok()
        });
        self.noter("coupures", coupees.map(f64::from));
    }

    fn bluetooth(&mut self) {
        let service = "org.bluez";
        let allume =
            self.bus(&[service, "/org/bluez/hci0", "org.bluez.Adapter1", "Powered"]).map(|v| v == "true");
        self.oui("bluetooth-allume", allume);
        self.demander("wifi-bande");
        if allume != Some(true) {
            if allume.is_none() {
                self.douter("casque");
            }
            return;
        }
        let arbre = self.monde.outil(Outil::Busctl, &["--timeout=3", "--list", "tree", service]);
        let Some(arbre) = arbre else { return self.douter("casque") };
        for appareil in
            arbre.lines().map(str::trim).filter(|l| l.contains("/dev_") && l.matches('/').count() == 4)
        {
            let lire = |p: &str| self.bus(&[service, appareil, "org.bluez.Device1", p]);
            let casque = lire("Icon").is_some_and(|i| i.starts_with("audio"));
            if casque && lire("Connected").as_deref() == Some("true") {
                let (nom, charge) =
                    (lire("Alias"), self.bus(&[service, appareil, "org.bluez.Battery1", "Percentage"]));
                self.dire("casque", nom);
                self.noter("casque-batterie", nombre(charge));
            }
        }
    }

    fn impression(&mut self) {
        let Some(liste) = self.monde.outil(Outil::Lpstat, &["-l", "-p", "-d"]) else {
            // Sans imprimante, l'outil peut rendre un échec. Le service qui répond fait la différence.
            let service = self.monde.outil(Outil::Lpstat, &["-r"]).unwrap_or_default();
            if !service.contains("is running") {
                self.douter("imprimante");
            }
            return;
        };
        let voulue =
            liste.lines().find_map(|l| l.split_once("destination: ")).map(|(_, n)| n.trim().to_owned());
        let premiere =
            liste.lines().find_map(|l| l.strip_prefix("printer ")?.split(' ').next()).map(str::to_owned);
        let Some(nom) = voulue.or(premiere) else { return };
        let mut dedans = false;
        for ligne in liste.lines() {
            if let Some(suite) = ligne.strip_prefix("printer ") {
                dedans = suite.split(' ').next() == Some(&nom);
                if dedans {
                    let etat = if suite.contains(" disabled ") { "disabled" } else { "active" };
                    self.dire("imprimante-etat", Some(etat.into()));
                }
            } else if let Some((_, alertes)) = ligne.split_once("Alerts: ").filter(|_| dedans) {
                self.dire("imprimante-alerte", Some(alertes.to_owned()).filter(|a| a.trim() != "none"));
            }
        }
        self.dire("imprimante", Some(nom));
        let travaux = self.monde.outil(Outil::Lpstat, &["-o"]).unwrap_or_default();
        self.noter("travaux", u32::try_from(travaux.lines().count()).ok().map(f64::from));
    }

    fn ecrans(&mut self) {
        let (mut branches, mut allumes) = (0_u32, 0_u32);
        for prise in self.monde.dossier("/sys/class/drm") {
            // eDP, LVDS et DSI sont l'écran de la machine.
            if !prise.contains('-') || ["eDP", "LVDS", "DSI", "Writeback"].iter().any(|p| prise.contains(p)) {
                continue;
            }
            let lire = |f: &str| {
                self.monde.fichier(&format!("/sys/class/drm/{prise}/{f}")).map(|t| t.trim().to_owned())
            };
            if lire("status").as_deref() == Some("connected") {
                branches += 1;
                allumes += u32::from(lire("enabled").as_deref() == Some("enabled"));
            }
        }
        self.noter("ecrans-branches", Some(f64::from(branches)));
        self.noter("ecrans-allumes", Some(f64::from(allumes)));
    }

    fn camera(&mut self) {
        self.demander("tout-coupe");
        let cameras = self.monde.dossier("/sys/class/video4linux").len();
        self.noter("camera", u32::try_from(cameras).ok().map(f64::from));
        let mut coupees = 0_u32;
        for appareil in self
            .monde
            .dossier("/sys/bus/usb/devices")
            .iter()
            .filter(|d| !d.contains(':') && !d.starts_with("usb"))
        {
            let permis = self.monde.fichier(&format!("/sys/bus/usb/devices/{appareil}/authorized"));
            coupees += u32::from(permis.is_some_and(|t| t.trim() == "0"));
        }
        self.noter("camera-coupee", Some(f64::from(coupees)));
        let etat = self.monde.outil(Outil::Wpctl, &["status"]).unwrap_or_default();
        // Sous « Video », « Streams » nomme qui la tient.
        let video = etat.split_once("\nVideo").map_or("", |(_, v)| v);
        let flux = video.split_once("Streams:").map_or("", |(_, s)| s.split("\n\n").next().unwrap_or(""));
        let tenue = flux.lines().find_map(|l| l.split_once(". ")).map(|(_, n)| n.trim().to_owned());
        self.dire("camera-occupee", tenue);
    }

    fn arrets(&mut self) {
        let liste =
            self.monde.outil(Outil::Coredumpctl, &["list", "--json=short", "--since=-1h", "--no-pager"]);
        let arrets: Vec<serde_json::Value> =
            liste.and_then(|t| serde_json::from_str(&t).ok()).unwrap_or_default();
        self.noter("arrets", u32::try_from(arrets.len()).ok().map(f64::from));
        let dernier =
            arrets.last().and_then(|a| a.get("exe")?.as_str()?.rsplit('/').next().map(str::to_owned));
        self.dire("arret-nom", dernier);
        // Les morts faute de mémoire, comptées par le noyau pour toute la session.
        let racine = format!("/sys/fs/cgroup{}", self.monde.session().applications);
        let evenements = self.monde.fichier(&format!("{racine}/memory.events")).unwrap_or_default();
        self.noter(
            "memoire-tuees",
            evenements.lines().find_map(|l| l.strip_prefix("oom_kill ")?.parse().ok()),
        );
    }

    fn maj(&mut self) {
        self.demander("place-octets");
        self.oui("maj-manuelle", Some(self.monde.existe("/etc/abib/maj-manuelle")));
        let nom = "sn.abib.Maj1";
        let etat = self.monde.outil(
            Outil::Busctl,
            &["--json=short", "--timeout=5", "call", nom, "/sn/abib/Maj1", nom, "Etat"],
        );
        let Some(v) = etat.and_then(|t| serde_json::from_str::<serde_json::Value>(&t).ok()) else { return };
        // `Etat` rend une structure, que busctl écrit en liste dans la liste des arguments.
        let champs = v.get("data").and_then(|d| d.get(0)).cloned().unwrap_or_default();
        let champ = |i: usize| champs.get(i).and_then(serde_json::Value::as_str).map(str::to_owned);
        self.dire("maj-etape", champ(0));
        self.dire("maj-erreur", champ(6));
    }

    fn veille(&mut self) {
        let nom = "org.freedesktop.login1";
        let demande = [
            "--json=short",
            "--timeout=3",
            "call",
            nom,
            "/org/freedesktop/login1",
            "org.freedesktop.login1.Manager",
            "ListInhibitors",
        ];
        let liste = self
            .monde
            .outil(Outil::Busctl, &demande)
            .and_then(|t| serde_json::from_str::<serde_json::Value>(&t).ok());
        let empeche = liste.as_ref().and_then(|v| {
            v.get("data")?.get(0)?.as_array()?.iter().find_map(|l| {
                let mot = |i: usize| l.get(i).and_then(serde_json::Value::as_str);
                (mot(3) == Some("block") && mot(0)?.split(':').any(|q| q == "sleep"))
                    .then(|| mot(1).map(str::to_owned))?
            })
        });
        self.dire("veille-empechee", empeche);
        self.noter("veille-echecs", nombre(self.monde.fichier("/sys/power/suspend_stats/fail")));
        self.dire("veille-appareil", self.monde.fichier("/sys/power/suspend_stats/last_failed_dev"));
    }

    fn heure(&mut self) {
        let nom = "org.freedesktop.timedate1";
        let lire = |p: &str| self.bus(&[nom, "/org/freedesktop/timedate1", nom, p]);
        let (auto, accordee, fuseau) = (lire("NTP"), lire("NTPSynchronized"), lire("Timezone"));
        self.oui("heure-auto", auto.map(|v| v == "true"));
        self.oui("heure-accordee", accordee.map(|v| v == "true"));
        self.dire("fuseau", fuseau);
        let annee = self.monde.fichier("/sys/class/rtc/rtc0/date");
        self.noter("horloge-annee", annee.and_then(|d| d.split('-').next()?.parse().ok()));
    }

    fn clavier(&mut self) {
        let xkb =
            self.monde.fichier("~/.config/cosmic/com.system76.CosmicComp/v1/xkb_config").unwrap_or_default();
        let choisi = xkb
            .lines()
            .find_map(|l| l.trim().strip_prefix("layout: \"")?.split(['"', ',']).next().map(str::to_owned));
        let nom = "org.freedesktop.locale1";
        let systeme = self.bus(&[nom, "/org/freedesktop/locale1", nom, "X11Layout"]);
        // Rien de choisi et rien de lu : on ne devine pas la disposition.
        if let Some(disposition) = choisi.filter(|c| !c.is_empty()).or(systeme) {
            // Une session en français avec un clavier américain : possible, mais c'est la première question à poser.
            let attendu = self.monde.session().langue == "fr" && disposition == "us";
            self.dire("clavier-attendu", attendu.then(|| "fr".into()));
            self.dire("clavier-disposition", Some(disposition));
        }
        let voyants = self.monde.dossier("/sys/class/leds").into_iter().filter(|l| l.ends_with("::capslock"));
        let mut allume = None;
        for v in voyants {
            let vu = nombre(self.monde.fichier(&format!("/sys/class/leds/{v}/brightness"))).map(|b| b > 0.0);
            allume = Some(allume.unwrap_or(false) || vu == Some(true));
        }
        self.oui("majuscules", allume);
        let collantes =
            self.monde.fichier("~/.config/cosmic/com.system76.CosmicComp/v1/accessibility_sticky_keys");
        self.oui("touches-collantes", collantes.map(|t| t.trim() == "true"));
    }
}

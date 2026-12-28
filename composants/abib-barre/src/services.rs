// SPDX-License-Identifier: GPL-3.0-or-later
//! Le Tiroir parle aux services d'ABIB. Rien ne s'affiche avant leur réponse (MOU-007).
use std::path::{Path, PathBuf};
use std::rc::Rc;
use std::time::Duration;

use abib_textes::Textes;
use chrono::{DateTime, Local};
use cosmic::iced::futures::StreamExt;
use tokio::sync::mpsc::UnboundedReceiver;
use zbus::{Connection, MatchRule, MessageStream};

use crate::captures::Vues;
use crate::copies::{self, Copies};
use crate::expliquer::{self, Idee};
use crate::feuille::{Acte, Annonce, Demande, Feuille, Onglet, Rangee, Signes};
use crate::fichiers::dossier_court;
use crate::garde::Garde;

abib_textes::textes!("barre");

#[derive(Clone, Debug)]
pub enum Recu {
    /// Ce qui l'a demandée, puis elle.
    Feuille(Demande, Box<Feuille>),
    /// Point, puis ce qui le sépare du document actuel.
    Apercu(String, String),
    Phrase(String),
    Annonce(Annonce),
    Explication(Idee),
    Signes(Signes),
    /// Les mots de ce qui capte, si l'écran part ailleurs, et si l'on n'en sait rien.
    Captures(Vec<String>, bool, bool),
    /// La session se verrouille : plus aucune copie à l'écran.
    Purge,
    /// L'écran de verrouillage est là, puis parti.
    Verrou(bool),
    /// Un document vient de revenir à une version d'avant.
    Rembobine,
    /// La phrase, puis la proposition : numéro, effet, ce que cela change.
    Comprise(String, Option<(u32, String, String)>),
    /// Une proposition acceptée ouvre quelque chose : genre et cible.
    Ouvrir(String, String),
}

struct Services {
    session: Connection,
    systeme: Option<Connection>,
    /// La feuille ouverte se relit quand son service dit qu'elle a changé.
    ouverte: Option<Demande>,
    signes: Signes,
    temoin_vu: bool,
    rembobine: bool,
    garde: Rc<Garde>,
    voie_copies: tokio::sync::mpsc::UnboundedSender<copies::Vue>,
}

type Issue<T> = Result<T, zbus::Error>;
type Point = (String, String, i64, i64, i64);
type Avis = (u32, String, String, String, Vec<(String, String)>, u8, i64, u32);
/// Condition, secondes restantes ou −1, puis réglage, valeur qui reviendra, valeur du moment.
type Provisoire = (u32, String, i64, Vec<(String, String, String)>);
/// Clé, nom, octets envoyés depuis cinq secondes, octets du jour, coupée.
type Envoi = (String, String, u64, u64, bool);

/// La clé de l'erreur du contrat, sans son préfixe.
fn cle(erreur: &zbus::Error) -> String {
    match erreur {
        zbus::Error::MethodError(nom, _, _) => nom.as_str().rsplit('.').next().unwrap_or_default().to_owned(),
        autre => autre.to_string(),
    }
}

fn moment(micros: i64) -> DateTime<Local> {
    DateTime::from_timestamp_micros(micros).unwrap_or_default().with_timezone(&Local)
}

fn quand(t: &Textes, micros: i64) -> String {
    t.quand(moment(micros), Local::now().date_naive())
}

async fn appeler<C, R>(bus: &Connection, service: &str, methode: &str, corps: &C) -> Issue<R>
where
    C: serde::Serialize + zbus::Type,
    R: serde::de::DeserializeOwned + zbus::Type,
{
    let (nom, chemin) = (format!("sn.abib.{service}"), format!("/sn/abib/{service}"));
    let appel = bus.call_method(Some(nom.as_str()), chemin.as_str(), Some(nom.as_str()), methode, corps);
    // Un service figé ne fige pas le Tiroir.
    #[expect(clippy::map_err_ignore, reason = "un délai passé n'a rien d'autre à dire")]
    let reponse = tokio::time::timeout(Duration::from_secs(10), appel)
        .await
        .map_err(|_| zbus::Error::Failure("sans réponse".into()))??;
    reponse.body().deserialize()
}

impl Services {
    async fn fil(&self, document: Option<&Path>) -> Feuille {
        let t = textes();
        let mut feuille = Feuille {
            titre: document
                .and_then(Path::file_name)
                .map_or_else(|| t.dire("fil-titre", &[]), |n| n.to_string_lossy().into_owned()),
            sous: document.map_or_else(
                || t.dire("fil-sous", &[]),
                |d| t.dire("fil-sous-ici", &[("ou", dossier_court(d).into())]),
            ),
            vide: t.dire("fil-vide", &[]),
            ..Feuille::default()
        };
        let portee = document.map_or_else(|| "recents".to_owned(), |d| format!("fichier:{}", d.display()));
        let points: Vec<Point> =
            match appeler(&self.session, "Fil1", "Lister", &(portee, 0_i64, 1000_u32)).await {
                Ok(points) => points,
                Err(_) => return arretee(feuille, "fil-arrete", "abib-fil.service"),
            };
        feuille.rangees = points.into_iter().map(|p| rangee_du_fil(t, p)).collect();
        nommer_les_homonymes(&mut feuille.rangees);
        if let Some(document) = document {
            for rangee in feuille.rangees.iter_mut().filter(|r| r.point.is_some()) {
                let oublier = Demande::AvantOubli(document.to_owned());
                rangee.actes.push(Acte::nouveau(t.dire("fil-oublier-tout", &[]), oublier));
            }
        }
        feuille
    }

    /// Entrée tout de suite ne perd rien : le premier choix garde tout.
    fn avant_oubli(document: &Path) -> Feuille {
        let t = textes();
        let choix = |dit: &str, mot: &str, quoi: Demande| Rangee {
            milieu: t.dire(dit, &[]),
            actes: vec![Acte::nouveau(t.dire(mot, &[]), quoi)],
            ..Rangee::default()
        };
        let d = || document.to_owned();
        Feuille {
            titre: document.file_name().unwrap_or_default().to_string_lossy().into_owned(),
            sous: t.dire("fil-oubli-sous", &[("ou", dossier_court(document).into())]),
            question: true,
            rangees: vec![
                choix("fil-garder-dit", "fil-garder", Demande::MontrerFil(Some(d()))),
                choix("fil-oublier-dit", "fil-oublier-tout", Demande::OublierFichier(d(), false)),
                choix("fil-prive-dit", "fil-prive", Demande::OublierFichier(d(), true)),
            ],
            ..Feuille::default()
        }
    }

    /// Un premier état seul ne donne rien où revenir (ACC-S2).
    async fn un_etat_passe(&self) -> bool {
        let points: Issue<Vec<Point>> =
            appeler(&self.session, "Fil1", "Lister", &("recents", 0_i64, 20_u32)).await;
        points.is_ok_and(|p| p.iter().any(|p| p.4 > 1))
    }

    async fn echeances(&self) -> Feuille {
        let t = textes();
        let mut feuille = Feuille {
            onglet: Onglet::Echeances,
            titre: t.dire("ech-titre", &[]),
            sous: t.dire("ech-sous", &[]),
            vide: t.dire("ech-vide", &[]),
            ..Feuille::default()
        };
        let Ok(liste) = appeler::<_, Vec<Provisoire>>(&self.session, "Echeance1", "Lister", &()).await else {
            return arretee(feuille, "ech-refusee", "abib-echeance.service");
        };
        for (id, condition, reste, reglages) in liste {
            for (reglage, origine, actuelle) in reglages {
                let origine = valeur(t, &reglage, &origine);
                feuille.rangees.push(Rangee {
                    gauche: t.dire(&format!("reglage-{reglage}"), &[]),
                    milieu: format!("{}, {}", valeur(t, &reglage, &actuelle), en_mots(t, &condition, reste)),
                    droite: t.dire("ech-revient", &[("valeur", origine.into())]),
                    actes: vec![
                        Acte::nouveau(t.dire("ech-retablir", &[]), Demande::Retablir(id)),
                        Acte::nouveau(t.dire("ech-garder", &[]), Demande::Garder(id)),
                        Acte::nouveau(t.dire("ech-prolonger", &[]), Demande::Prolonger(id)),
                    ],
                    provisoire: true,
                    ..Rangee::default()
                });
            }
        }
        let rappels: Vec<(u32, String, i64)> =
            appeler(&self.session, "Echeance1", "Rappels", &()).await.unwrap_or_default();
        for (id, texte, reste) in rappels {
            // Le service rend des secondes entières : sans cette seconde, 9:00 se lirait 8:59.
            let quand = Local::now() + chrono::TimeDelta::seconds(reste.max(0).saturating_add(1));
            feuille.rangees.push(Rangee {
                gauche: t.dire("ech-rappel", &[]),
                milieu: texte,
                droite: t.quand(quand, Local::now().date_naive()),
                actes: vec![Acte::nouveau(t.dire("ech-oublier", &[]), Demande::OublierRappel(id))],
                ..Rangee::default()
            });
        }
        feuille
    }

    /// Pas plus d'une seconde : la ligne du web attend cette réponse.
    async fn comprendre(&self, texte: String) -> Recu {
        let appel = appeler::<_, (u32, String, String)>(&self.session, "Assistant1", "Comprendre", &texte);
        let sue = tokio::time::timeout(Duration::from_secs(1), appel).await;
        Recu::Comprise(texte, sue.ok().and_then(Result::ok).filter(|(numero, ..)| *numero != 0))
    }

    async fn faire(&self, numero: u32) -> Recu {
        match appeler::<_, (String, String)>(&self.session, "Assistant1", "Faire", &numero).await {
            Ok((genre, dit)) if genre == "dit" => Recu::Phrase(dit),
            Ok((genre, cible)) => Recu::Ouvrir(genre, cible),
            Err(_) => Recu::Phrase(textes().dire("proposition-ratee", &[])),
        }
    }

    async fn envois(&self) -> Issue<Vec<Envoi>> {
        let bus = self.systeme.as_ref().ok_or(zbus::Error::InterfaceNotFound)?;
        appeler(bus, "Temoin1", "Etat", &()).await
    }

    async fn sort(&self) -> Feuille {
        let t = textes();
        let mut feuille = Feuille {
            onglet: Onglet::Sort,
            titre: t.dire("sort-titre", &[]),
            sous: t.dire("sort-sous", &[]),
            vide: t.dire("sort-vide", &[]),
            ..Feuille::default()
        };
        // Sans image qui part, une session ouverte n'est encore qu'une question posée à la personne.
        if self.garde.vues.borrow().inconnues {
            feuille.sous = t.dire("capture-inconnue-dit", &[]);
        }
        let ecran = self.garde.vues.borrow().ecran;
        if ecran {
            for (session, application) in crate::prise::partages(&self.session).await {
                feuille.rangees.push(Rangee {
                    gauche: application,
                    milieu: t.dire("partage-ecran", &[]),
                    actes: vec![Acte::nouveau(
                        t.dire("partage-arreter", &[]),
                        Demande::FinirPartage(session),
                    )],
                    sort: true,
                    ..Rangee::default()
                });
            }
        }
        let Ok(envois) = self.envois().await else {
            feuille.vide = t.dire("sort-arrete", &[]);
            return feuille;
        };
        for (cle, nom, recent, jour, coupee) in envois {
            let actes = if cle == "systeme" {
                Vec::new()
            } else if coupee {
                vec![Acte::nouveau(t.dire("sort-rendre", &[]), Demande::Rendre(cle))]
            } else {
                vec![
                    Acte::nouveau(t.dire("sort-couper", &[]), Demande::Couper(cle.clone(), 0)),
                    Acte::nouveau(t.dire("sort-couper-heure", &[]), Demande::Couper(cle, 3600)),
                ]
            };
            feuille.rangees.push(Rangee {
                gauche: if nom == "systeme" { t.dire("sort-systeme", &[]) } else { nom },
                milieu: if coupee { t.dire("sort-coupe", &[]) } else { String::new() },
                droite: t.taille(jour),
                actes,
                sort: recent > 0 && !coupee,
                ..Rangee::default()
            });
        }
        feuille
    }

    async fn liste_des_avis(&self) -> Issue<Vec<Avis>> {
        appeler(&self.session, "Avis1", "Lister", &()).await
    }

    async fn avis(&self) -> Feuille {
        let t = textes();
        let mut feuille = Feuille {
            onglet: Onglet::Avis,
            titre: t.dire("avis-titre", &[]),
            sous: t.dire("avis-sous", &[]),
            vide: t.dire("avis-vide", &[]),
            ..Feuille::default()
        };
        let Ok(liste) = self.liste_des_avis().await else {
            return arretee(feuille, "avis-arrete", "abib-avis.service");
        };
        for (id, application, titre, corps, actions, _, recu, nombre) in liste {
            let mut actes: Vec<_> = actions
                .into_iter()
                .map(
                    |(cle, mot)| {
                        if cle == "default" { (cle, t.dire("avis-ouvrir", &[])) } else { (cle, mot) }
                    },
                )
                .take(2)
                .map(|(cle, mot)| Acte::nouveau(mot, Demande::Repondre(id, cle)))
                .collect();
            actes.push(Acte::nouveau(t.dire("avis-retirer", &[]), Demande::RetirerAvis(id)));
            actes.push(Acte::nouveau(t.dire("avis-muet", &[]), Demande::CouperAvis(application)));
            feuille.rangees.push(Rangee {
                gauche: quand(t, recu.saturating_mul(1_000_000)),
                milieu: if corps.is_empty() {
                    titre
                } else {
                    format!("{titre}\u{a0}: {}", corps.replace('\n', " "))
                },
                droite: if nombre > 1 {
                    t.dire("avis-nombre", &[("n", nombre.into())])
                } else {
                    String::new()
                },
                actes,
                ..Rangee::default()
            });
        }
        feuille
    }

    fn liste_des_copies(&self) -> Feuille {
        let t = textes();
        let copies = self.garde.copies.borrow();
        let rangees = copies.lignes().map(|(numero, texte)| Rangee {
            milieu: texte,
            actes: vec![
                Acte::nouveau(t.dire("copies-reprendre", &[]), Demande::Reprendre(numero)),
                Acte::nouveau(t.dire("copies-oublier", &[]), Demande::OublierCopie(numero)),
                Acte::nouveau(t.dire("copies-tout-oublier", &[]), Demande::OublierCopies),
            ],
            ..Rangee::default()
        });
        let eteint = !Copies::active();
        Feuille {
            onglet: Onglet::Copies,
            titre: t.dire("copies-titre", &[]),
            sous: t.dire(if eteint { "copies-eteint-dit" } else { "copies-sous" }, &[]),
            vide: t.dire(if eteint { "copies-eteint" } else { "copies-vide" }, &[]),
            rangees: rangees.collect(),
            ..Feuille::default()
        }
    }

    async fn feuille(&self) -> Option<Feuille> {
        Some(match self.ouverte.as_ref()? {
            Demande::MontrerFil(document) => self.fil(document.as_deref()).await,
            Demande::AvantOubli(document) => Self::avant_oubli(document),
            Demande::Montrer(Onglet::Fil) => self.fil(None).await,
            Demande::Montrer(Onglet::Echeances) => self.echeances().await,
            Demande::Montrer(Onglet::Sort) => self.sort().await,
            Demande::Montrer(Onglet::Avis) => self.avis().await,
            Demande::Montrer(Onglet::Copies) => self.liste_des_copies(),
            Demande::Montrer(Onglet::Raccourcis) => raccourcis(),
            // La Barre l'a déjà : elle vient du compositeur.
            _ => return None,
        })
    }

    async fn compter(&mut self) {
        let provisoires: Vec<Provisoire> =
            appeler(&self.session, "Echeance1", "Lister", &()).await.unwrap_or_default();
        self.signes.echeances = provisoires.len();
        self.signes.avis = self.liste_des_avis().await.map_or(0, |l| l.len());
        self.mesurer().await;
    }

    async fn mesurer(&mut self) {
        match self.envois().await {
            Ok(envois) => {
                self.temoin_vu = true;
                self.signes.temoin_arrete = false;
                let mut actifs: Vec<_> =
                    envois.into_iter().filter(|e| e.2 > 10_000 && !e.4).map(|e| (e.1, e.2)).collect();
                actifs.sort_by_key(|e| std::cmp::Reverse(e.1));
                actifs.truncate(2);
                self.signes.envois = actifs;
            }
            Err(_) => {
                // Sur une machine sans Témoin, comme un banc d'essai, il n'y a rien à annoncer.
                self.signes.temoin_arrete = self.temoin_vu;
                self.signes.envois.clear();
            }
        }
    }

    /// Fait ce qui est demandé. Rend la phrase à dire.
    async fn agir(&mut self, demande: Demande) -> Option<String> {
        let t = textes();
        let bus = &self.session;
        let issue: Issue<()> = match demande {
            Demande::Montrer(_)
            | Demande::MontrerFil(_)
            | Demande::AvantOubli(_)
            | Demande::Fermer
            | Demande::Apercu(_)
            | Demande::Comprendre(_)
            | Demande::Faire(_) => return None,
            Demande::Restaurer(point, mode, date) => {
                let mut mode = mode;
                let mut issue = appeler::<_, String>(bus, "Fil1", "Restaurer", &(&point, mode)).await;
                // Ouvert ailleurs : la copie à côté ne touche à rien, et la phrase dit comment remplacer (FIL-004).
                let ouvert = issue.as_ref().is_err_and(|e| cle(e) == "FichierOuvert");
                if ouvert {
                    mode = "copie";
                    issue = appeler(bus, "Fil1", "Restaurer", &(&point, mode)).await;
                }
                return Some(match issue {
                    Ok(_) if mode == "place" => {
                        self.rembobine = true;
                        t.dire("fil-revenu", &[("quand", date.into())])
                    }
                    Ok(chemin) => {
                        let nom = PathBuf::from(chemin)
                            .file_name()
                            .unwrap_or_default()
                            .to_string_lossy()
                            .into_owned();
                        t.dire(if ouvert { "fil-ouvert" } else { "fil-copie-faite" }, &[("nom", nom.into())])
                    }
                    Err(e) => refus(t, &e),
                });
            }
            Demande::Oublier(point) => appeler(bus, "Fil1", "Oublier", &format!("point:{point}")).await,
            Demande::OublierFichier(document, prive) => {
                let quoi = format!("{}:{}", if prive { "prive" } else { "fichier" }, document.display());
                let issue = appeler::<_, ()>(bus, "Fil1", "Oublier", &quoi).await;
                return Some(match issue {
                    Ok(()) => t.dire(if prive { "fil-prive-fait" } else { "fil-oublie" }, &[]),
                    Err(e) => refus(t, &e),
                });
            }
            Demande::Garder(id) => appeler(bus, "Echeance1", "Garder", &id).await,
            Demande::OublierRappel(id) => appeler(bus, "Echeance1", "OublierRappel", &id).await,
            Demande::Retablir(id) => appeler(bus, "Echeance1", "Retablir", &id).await,
            Demande::Prolonger(id) => appeler(bus, "Echeance1", "Prolonger", &(id, "duree:3600")).await,
            Demande::Appliquer(reglage, valeur, condition) => {
                let issue: Issue<u32> =
                    appeler(bus, "Echeance1", "Appliquer", &(vec![(reglage, valeur)], condition)).await;
                return issue.is_err().then(|| t.dire("ech-refusee", &[]));
            }
            Demande::Couper(cle, duree) => self.temoin("Couper", &(cle, duree)).await,
            Demande::Rendre(cle) => self.temoin("Retablir", &cle).await,
            Demande::Reprendre(numero) => {
                let texte = self.garde.copies.borrow().texte(numero);
                let prise = match texte {
                    Some(texte) => tokio::task::spawn_blocking(move || copies::reprendre(&texte)).await,
                    None => Ok(Err(std::io::Error::other("copie oubliée"))),
                };
                return Some(
                    t.dire(if matches!(prise, Ok(Ok(()))) { "copies-reprise" } else { "copies-ratee" }, &[]),
                );
            }
            Demande::OublierCopie(numero) => {
                self.garde.copies.borrow_mut().oublier(numero);
                return None;
            }
            Demande::OublierCopies => {
                self.garde.copies.borrow_mut().vider();
                return Some(t.dire("copies-oubliees", &[]));
            }
            Demande::RelireCopies => {
                self.garde.copies.borrow_mut().suivre_le_reglage(&self.voie_copies);
                return None;
            }
            Demande::FinirPartage(session) => {
                let issue = crate::prise::finir(bus, &session).await;
                return Some(t.dire(if issue.is_ok() { "partage-fini" } else { "partage-tenu" }, &[]));
            }
            Demande::ToutCouper => return Some(self.tout_couper().await),
            Demande::Repondre(id, action) => appeler(bus, "Avis1", "Agir", &(id, action)).await,
            Demande::RetirerAvis(id) => appeler(bus, "Avis1", "Retirer", &id).await,
            Demande::CouperAvis(application) => {
                appeler(bus, "Avis1", "Regler", &(application, "coupee")).await
            }
            Demande::Relancer(unite) => {
                let systemd = "org.freedesktop.systemd1";
                let corps = &(unite, "replace");
                let chemin = "/org/freedesktop/systemd1";
                let gerant = "org.freedesktop.systemd1.Manager";
                let issue = bus.call_method(Some(systemd), chemin, Some(gerant), "RestartUnit", corps).await;
                tokio::time::sleep(Duration::from_millis(600)).await;
                issue.map(drop)
            }
        };
        issue.err().map(|e| refus(t, &e))
    }

    async fn temoin<C: serde::Serialize + zbus::Type>(&self, methode: &str, corps: &C) -> Issue<()> {
        let bus = self.systeme.as_ref().ok_or(zbus::Error::InterfaceNotFound)?;
        appeler(bus, "Temoin1", methode, corps).await
    }

    /// Le même geste coupe, puis rend (TEM-008). Dit ce qui n'a pas pu l'être.
    async fn tout_couper(&self) -> String {
        let t = textes();
        // Le Témoin s'en souvient après une nouvelle session, pas la marque : le geste rend alors, sans recouper.
        let coupe = crate::systeme::marque_tout_coupe() || self.tout_est_coupe().await;
        let mut restes = Vec::new();
        if let Err(erreur) = self.temoin("ToutCouper", &!coupe).await {
            // Le réseau tient parfois sans la caméra. L'inverse ne se sait pas : on nomme les deux.
            let camera =
                matches!(&erreur, zbus::Error::MethodError(nom, ..) if nom.ends_with(".CameraRestante"));
            if !camera {
                restes.push(t.dire("reglage-reseau", &[]));
            }
            restes.push(t.dire("capture-camera", &[]));
        }
        let micro = tokio::task::spawn_blocking(move || crate::systeme::couper_micro(!coupe)).await;
        if !micro.unwrap_or(false) {
            restes.push(t.dire("capture-micro", &[]));
        }
        let entier = restes.is_empty();
        // Ce qui n'a pas pu être rendu reste à rendre : le même geste réessaie.
        crate::systeme::marquer_tout_coupe(!coupe || !entier);
        match (coupe, entier) {
            (false, false) => t.dire("tout-echec", &[("quoi", restes.join(", ").into())]),
            (false, true) => t.dire("tout-coupe", &[]),
            (true, false) => t.dire("tout-tenu", &[("quoi", restes.join(", ").into())]),
            (true, true) => t.dire("tout-rendu", &[]),
        }
    }

    async fn tout_est_coupe(&self) -> bool {
        let Some(bus) = &self.systeme else { return false };
        let (nom, chemin) = ("sn.abib.Temoin1", "/sn/abib/Temoin1");
        let proprietes = Some("org.freedesktop.DBus.Properties");
        let issue = bus.call_method(Some(nom), chemin, proprietes, "Get", &(nom, "ToutEstCoupe")).await;
        let lu = issue.ok().and_then(|r| r.body().deserialize::<zbus::OwnedVariant>().ok());
        lu.and_then(|v| bool::try_from(v).ok()).unwrap_or(false)
    }

    async fn apercu(&self, point: &str) -> Option<String> {
        let t = textes();
        let (genre, _, ecarts): (String, String, Vec<(String, String)>) =
            appeler(&self.session, "Fil1", "Apercu", &point).await.ok()?;
        if genre != "texte" {
            return None;
        }
        // Vu depuis l'état gardé : ce que le document actuel a perdu est « en plus » ici.
        let plus: Vec<_> = ecarts.iter().filter(|e| e.0 == "-").map(|e| e.1.as_str()).collect();
        let moins: Vec<_> = ecarts.iter().filter(|e| e.0 == "+").map(|e| e.1.as_str()).collect();
        let court = |texte: &str| texte.chars().take(40).collect::<String>();
        Some(match (plus.as_slice(), moins.as_slice()) {
            ([], []) => t.dire("fil-pareil", &[]),
            ([un], []) => t.dire("fil-ajoute", &[("texte", court(un).into())]),
            ([], [un]) => t.dire("fil-retire", &[("texte", court(un).into())]),
            (p, m) => t.dire("fil-ecarts", &[("plus", p.len().into()), ("moins", m.len().into())]),
        })
    }

    async fn annonce(&self, id: u32) -> Option<Annonce> {
        let liste = self.liste_des_avis().await.ok()?;
        let (id, application, titre, corps, _, niveau, ..) = liste.into_iter().find(|a| a.0 == id)?;
        Some(Annonce { id, application, titre, corps: corps.replace('\n', " "), importante: niveau == 2 })
    }
}

fn arretee(mut feuille: Feuille, phrase: &str, unite: &'static str) -> Feuille {
    let t = textes();
    feuille.rangees = vec![Rangee {
        milieu: t.dire(phrase, &[]),
        actes: vec![Acte::nouveau(t.dire("relancer", &[]), Demande::Relancer(unite))],
        ..Rangee::default()
    }];
    feuille
}

fn refus(t: &Textes, erreur: &zbus::Error) -> String {
    match cle(erreur).as_str() {
        "PlaceInsuffisante" => t.dire("fil-place", &[]),
        "ActionExpiree" => t.dire("avis-expire", &[]),
        autre => t.dire("echec", &[("raison", autre.into())]),
    }
}

/// Deux documents du même nom se distinguent par leur dossier (FIL-002).
fn nommer_les_homonymes(rangees: &mut [Rangee]) {
    let noms: Vec<String> = rangees.iter().map(|r| r.milieu.clone()).collect();
    for rangee in rangees.iter_mut() {
        if let Some(Demande::MontrerFil(Some(chemin))) = rangee.actes.first().map(|a| &a.quoi)
            && noms.iter().filter(|n| **n == rangee.milieu).count() > 1
        {
            rangee.milieu = format!("{}, {}", rangee.milieu, dossier_court(chemin));
        }
    }
}

fn rangee_du_fil(t: &Textes, (nature, id, debut, fin, taille): Point) -> Rangee {
    let taille = u64::try_from(taille).unwrap_or(0);
    if let Some(raison) = nature.strip_prefix("trou:") {
        let raison = t.dire(&format!("fil-raison-{raison}"), &[]);
        return Rangee {
            gauche: format!("{} – {}", quand(t, debut), moment(fin).format("%-H:%M")),
            milieu: t.dire("fil-trou", &[("raison", raison.into())]),
            ..Rangee::default()
        };
    }
    let date = quand(t, fin);
    if nature == "fichier" {
        let chemin = PathBuf::from(&id);
        return Rangee {
            gauche: date,
            milieu: chemin.file_name().unwrap_or_default().to_string_lossy().into_owned(),
            droite: t.dire("fil-etats", &[("n", taille.into())]),
            actes: vec![Acte::nouveau(t.dire("fil-voir", &[]), Demande::MontrerFil(Some(chemin)))],
            ..Rangee::default()
        };
    }
    let marque = match nature.as_str() {
        "depart" => format!("{}, {}", t.dire("fil-depart", &[]), t.taille(taille)),
        "avant" => format!("{}, {}", t.dire("fil-avant", &[]), t.taille(taille)),
        _ => t.taille(taille),
    };
    Rangee {
        droite: marque,
        actes: vec![
            Acte::nouveau(
                t.dire("fil-revenir", &[("quand", date.clone().into())]),
                Demande::Restaurer(id.clone(), "place", date.clone()),
            ),
            Acte::nouveau(t.dire("fil-copie", &[]), Demande::Restaurer(id.clone(), "copie", date.clone())),
            Acte::nouveau(t.dire("fil-oublier", &[]), Demande::Oublier(id.clone())),
        ],
        gauche: date,
        point: Some(id),
        ..Rangee::default()
    }
}

/// Une valeur du contrat, dans les mots de l'écran.
fn valeur(t: &Textes, reglage: &str, brute: &str) -> String {
    match (reglage, brute) {
        ("lumiere" | "volume", n) => format!("{n}\u{a0}%"),
        (_, "true") => t.dire("oui", &[]),
        (_, "false") => t.dire("non", &[]),
        (_, autre) => autre.to_owned(),
    }
}

fn en_mots(t: &Textes, condition: &str, reste: i64) -> String {
    let (genre, nom) = condition.split_once(':').unwrap_or((condition, ""));
    match genre {
        "peripherique" => t.dire("ech-debranche", &[]),
        "lieu" => t.dire("ech-lieu", &[("nom", nom.into())]),
        "application" => t.dire("ech-fermeture", &[("nom", nom.into())]),
        "session" => t.dire("ech-session", &[]),
        _ => {
            let fin = Local::now() + chrono::TimeDelta::seconds(reste.max(0));
            t.dire("ech-jusqua", &[("quand", t.quand(fin, Local::now().date_naive()).into())])
        }
    }
}

fn raccourcis() -> Feuille {
    let t = textes();
    // Les touches se lisent sur le clavier : elles gardent leur nom.
    // Mona Sans n'a de dessin ni pour les touches de page, ni pour l'espace : elles sont nommées (LNG-001).
    let (maj, echap, impr, pages, espace) = if t.langue == abib_textes::Langue::Francais {
        ("Maj", "Échap", "Impr", "Page préc. Page suiv.", "Espace")
    } else {
        ("Shift", "Esc", "Print", "Page Up Page Down", "Space")
    };
    let liste = [
        ("Super".to_owned(), "recherche"),
        ("Super Z".to_owned(), "fil"),
        (format!("Super {maj} Z"), "fil-systeme"),
        ("Super T".to_owned(), "echeances"),
        ("Super N".to_owned(), "avis"),
        (format!("Super {echap}"), "couper"),
        ("Super Tab".to_owned(), "fenetres"),
        ("Super ← ↑ → ↓".to_owned(), "placer"),
        ("Super 1 … 9".to_owned(), "rang"),
        ("Super Q".to_owned(), "fermer"),
        (format!("Super {pages}"), "espace"),
        ("Super L".to_owned(), "verrou"),
        (format!("Super {espace}"), "clavier"),
        (impr.to_owned(), "capture"),
        ("Super V".to_owned(), "copies"),
        ("Super Alt S".to_owned(), "lecteur"),
        (format!("Super Ctrl {maj} B"), "ecran-noir"),
    ];
    Feuille {
        onglet: Onglet::Raccourcis,
        titre: t.dire("raccourcis-titre", &[]),
        sous: t.dire("raccourcis-sous", &[]),
        rangees: liste
            .into_iter()
            .map(|(gauche, cle)| Rangee {
                gauche,
                milieu: t.dire(&format!("rac-{cle}"), &[]),
                actes: vec![Acte::nouveau(t.dire("carte-titre", &[]), Demande::Montrer(Onglet::Carte))],
                ..Rangee::default()
            })
            .collect(),
        ..Feuille::default()
    }
}

async fn ecouter(bus: &Connection) -> Issue<MessageStream> {
    let regle =
        MatchRule::builder().msg_type(zbus::message::Type::Signal).path_namespace("/sn/abib").build()?;
    MessageStream::for_match_rule(regle, bus, std::num::NonZeroUsize::new(64)).await
}

/// Logind prie une session de se verrouiller. Celle d'une autre personne efface aussi : mieux vaut trop que pas assez.
async fn verrou(
    bus: &Connection,
) -> Issue<impl StreamExt<Item = zbus::Result<zbus::Message>> + Unpin + use<>> {
    let regle = MatchRule::builder()
        .msg_type(zbus::message::Type::Signal)
        .interface("org.freedesktop.login1.Session")
        .member("Lock")
        .build()?;
    let verrou = MessageStream::for_match_rule(regle, bus, None).await?;
    // Avant la veille, le verrou se ferme seul, sans que logind le demande.
    let regle = MatchRule::builder()
        .msg_type(zbus::message::Type::Signal)
        .interface("org.freedesktop.login1.Manager")
        .member("PrepareForSleep")
        .build()?;
    let veille = MessageStream::for_match_rule(regle, bus, None).await?;
    Ok(cosmic::iced::futures::stream::select(verrou, veille))
}

/// Tient jusqu'à la fin de la Barre. `captures` : ce que PipeWire dit du micro, de la caméra et de l'écran.
pub async fn servir(
    demandes: UnboundedReceiver<Demande>,
    captures: UnboundedReceiver<Vues>,
    dire: impl Fn(Recu),
) -> Issue<()> {
    let session = zbus::connection::Builder::session()
        .method_timeout(std::time::Duration::from_secs(120))
        .build()
        .await?;
    let systeme = zbus::connection::Builder::system()
        .method_timeout(std::time::Duration::from_secs(120))
        .build()
        .await
        .ok();
    let signaux = ecouter(&session).await?;
    let signaux_systeme = match &systeme {
        Some(bus) => ecouter(bus).await.ok(),
        None => None,
    };
    let verrous = match &systeme {
        Some(bus) => verrou(bus).await.ok(),
        None => None,
    };
    let (voie_copies, copiees) = tokio::sync::mpsc::unbounded_channel();
    let garde = Rc::new(Garde::default());
    let s = Services {
        session,
        systeme,
        ouverte: None,
        signes: Signes::default(),
        temoin_vu: false,
        rembobine: false,
        garde: Rc::clone(&garde),
        voie_copies: voie_copies.clone(),
    };
    // Les deux boucles partagent un fil : pendant que l'une attend un service, l'autre protège.
    tokio::select! {
        issue = s.repondre(demandes, signaux, signaux_systeme, &dire) => issue,
        () = garde.tenir(verrous, captures, (voie_copies, copiees), &dire) => Ok(()),
    }
}

impl Services {
    async fn repondre(
        mut self,
        mut demandes: UnboundedReceiver<Demande>,
        mut signaux: MessageStream,
        mut signaux_systeme: Option<MessageStream>,
        dire: &impl Fn(Recu),
    ) -> Issue<()> {
        let s = &mut self;
        let garde = Rc::clone(&s.garde);
        s.compter().await;
        dire(Recu::Signes(s.signes.clone()));
        // Le Témoin prévient quand il change. Ce battement-ci ne sert qu'à voir qu'il est mort (TEM-S4).
        let mut battement = tokio::time::interval(Duration::from_secs(5));
        // Une demande arrivée pendant qu'on en sautait une autre.
        let mut suivante = None;
        loop {
            let systeme_dit = async {
                match &mut signaux_systeme {
                    Some(flux) => flux.next().await,
                    None => std::future::pending().await,
                }
            };
            tokio::select! {
                demande = async { match suivante.take() { Some(d) => Some(d), None => demandes.recv().await } } => {
                    let Some(mut demande) = demande else { return Ok(()) };
                    // Une lettre de plus, et la phrase d'avant ne vaut plus la peine d'être comprise.
                    while matches!(demande, Demande::Comprendre(_)) {
                        match demandes.try_recv() {
                            Ok(neuve @ Demande::Comprendre(_)) => demande = neuve,
                            Ok(autre) => { suivante = Some(autre); break }
                            Err(_) => break,
                        }
                    }
                    match demande {
                        Demande::Apercu(point) => {
                            if let Some(texte) = s.apercu(&point).await {
                                dire(Recu::Apercu(point, texte));
                            }
                            continue;
                        }
                        Demande::Comprendre(texte) => {
                            dire(s.comprendre(texte).await);
                            continue;
                        }
                        Demande::Faire(numero) => {
                            let recu = s.faire(numero).await;
                            s.compter().await;
                            dire(Recu::Signes(s.signes.clone()));
                            dire(recu);
                            continue;
                        }
                        Demande::Fermer => { s.ouverte = None; continue; }
                        Demande::Montrer(_) | Demande::MontrerFil(_) | Demande::AvantOubli(_) => {
                            if demande == Demande::Montrer(Onglet::Copies) { garde.demander(); }
                            s.ouverte = Some(demande);
                        }
                        autre => {
                            if let Some(feuille) = autre.feuille() { s.ouverte = feuille; }
                            let phrase = s.agir(autre).await;
                            s.compter().await;
                            dire(Recu::Signes(s.signes.clone()));
                            if let Some(phrase) = phrase {
                                dire(Recu::Phrase(phrase));
                            }
                            if std::mem::take(&mut s.rembobine) {
                                dire(Recu::Rembobine);
                            }
                        }
                    }
                }
                Some(signal) = signaux.next() => {
                    let Ok(signal) = signal else { continue };
                    let nom = signal.header().member().map(|m| m.as_str().to_owned()).unwrap_or_default();
                    if nom == "Arrive"
                        && let Ok((id, true, _)) = signal.body().deserialize::<(u32, bool, bool)>()
                        && let Some(annonce) = s.annonce(id).await
                    {
                        dire(Recu::Annonce(annonce));
                    }
                    if nom == "PointAjoute" && expliquer::attend(Idee::Fil) && s.un_etat_passe().await {
                        dire(Recu::Explication(Idee::Fil));
                    }
                    if nom != "PointAjoute" {
                        s.compter().await;
                        dire(Recu::Signes(s.signes.clone()));
                    }
                }
                () = garde.change.notified() => {
                    if !matches!(s.ouverte, Some(Demande::Montrer(Onglet::Copies | Onglet::Sort))) { continue; }
                }
                Some(_) = systeme_dit => {
                    s.mesurer().await;
                    dire(Recu::Signes(s.signes.clone()));
                    if !matches!(s.ouverte, Some(Demande::Montrer(Onglet::Sort))) { continue; }
                }
                _ = battement.tick(), if s.temoin_vu => {
                    let avant = s.signes.clone();
                    s.mesurer().await;
                    if avant != s.signes { dire(Recu::Signes(s.signes.clone())); }
                    continue;
                }
            }
            if let Some(feuille) = s.feuille().await
                && let Some(pour) = s.ouverte.clone()
            {
                dire(Recu::Feuille(pour, Box::new(feuille)));
            }
        }
    }
}

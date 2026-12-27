// SPDX-License-Identifier: GPL-3.0-or-later
//! Ce que bootc a vraiment laissé pour le prochain démarrage. Tant qu'on ne l'a pas relu, ou qu'une version étrangère
//! n'est pas partie, l'extinction ne pose rien (MAJ-002, PUB-001).
use std::path::Path;

use crate::domaine::{Controle, Machine, Pose, Version, pose};
use crate::journal;

/// `ostree-finalize-staged.service` la regarde avant de poser la version. En mémoire vive, comme ce qu'elle retient.
const RETENUE: &str = "/run/abib-maj-retenue";

#[derive(Debug, PartialEq, Eq)]
pub(crate) enum Suite {
    /// La version posée, et rien d'autre.
    Posee(Version),
    /// Rien de neuf. Ce qui était prêt l'est encore.
    Rien(Option<Version>),
    /// Une version étrangère, partie pour de bon.
    Ecartee(Option<Version>),
    /// Rien n'est sûr : la retenue reste, et l'on y revient. Vrai : une version étrangère est encore là.
    EnAttente(bool),
}

/// Les gestes qui touchent la machine, remplacés dans les essais.
pub(crate) struct Gestes<'a> {
    pub(crate) statut: &'a dyn Fn() -> Result<Machine, String>,
    pub(crate) retirer: &'a dyn Fn() -> Result<(), String>,
    pub(crate) retenir: &'a dyn Fn(bool) -> Result<(), String>,
}

pub(crate) fn retenir(oui: bool) -> Result<(), String> {
    let lieu = Path::new(RETENUE);
    let issue = if oui { std::fs::write(lieu, b"") } else { std::fs::remove_file(lieu) };
    match issue {
        Err(e) if e.kind() != std::io::ErrorKind::NotFound => Err(format!("{RETENUE} : {e}")),
        _ => Ok(()),
    }
}

fn dit(issue: Result<(), String>) -> bool {
    issue.map_err(|e| journal(&e)).is_ok()
}

pub(crate) fn conclure(controle: &Controle, gestes: &Gestes<'_>) -> Suite {
    let machine = match (gestes.statut)() {
        Ok(machine) => machine,
        Err(e) => {
            journal(&format!("version posée non relue : {e}"));
            dit((gestes.retenir)(true));
            return Suite::EnAttente(false);
        }
    };
    let suite = match (pose(controle.avant.as_ref(), machine.prete.as_ref(), &controle.voulue), machine.prete)
    {
        (Pose::Echangee, prete) if controle.stricte => {
            journal(&format!("version posée différente de l'annoncée : {prete:?}"));
            dit((gestes.retenir)(true));
            dit((gestes.retirer)());
            // La réponse du programme ne suffit pas : on relit ce qui démarrera.
            match (gestes.statut)() {
                Ok(m) if m.prete.as_ref().map(|v| &v.empreinte) != prete.as_ref().map(|v| &v.empreinte) => {
                    Suite::Ecartee(m.prete)
                }
                autre => {
                    journal(&format!("version étrangère encore là : {autre:?}"));
                    return Suite::EnAttente(true);
                }
            }
        }
        (Pose::Inchangee, prete) => Suite::Rien(prete),
        (_, Some(prete)) => Suite::Posee(prete),
        (_, None) => Suite::Rien(None),
    };
    dit((gestes.retenir)(false));
    suite
}

#[cfg(test)]
#[allow(clippy::unwrap_used, reason = "essai")]
mod essais {
    use std::cell::{Cell, RefCell};

    use super::*;

    fn v(nom: &str) -> Version {
        Version { nom: nom.into(), empreinte: format!("sha256:{nom}") }
    }

    /// Une machine jouée : ce que chaque lecture du statut répond, et si le retrait marche.
    fn jouer(controle: &Controle, lectures: &[Option<Option<&str>>], retire: bool) -> (Suite, bool, u8) {
        let lectures = RefCell::new(lectures.iter());
        let (retenue, retraits) = (Cell::new(false), Cell::new(0));
        let gestes = Gestes {
            statut: &|| {
                let prete = lectures.borrow_mut().next().unwrap().ok_or("occupé")?;
                Ok(Machine { courante: v("1"), prete: prete.map(v), ..Machine::default() })
            },
            retirer: &|| {
                retraits.set(retraits.get() + 1);
                if retire { Ok(()) } else { Err("refusé".into()) }
            },
            retenir: &|oui| {
                retenue.set(oui);
                Ok(())
            },
        };
        let suite = conclure(controle, &gestes);
        (suite, retenue.get(), retraits.get())
    }

    fn controle(stricte: bool) -> Controle {
        Controle { voulue: v("2"), avant: None, stricte }
    }

    #[test]
    fn maj_002_une_version_etrangere_reste_retenue_tant_qu_elle_est_la() {
        let c = controle(true);
        assert_eq!(jouer(&c, &[Some(Some("9")), Some(None)], true), (Suite::Ecartee(None), false, 1));
        // Le retrait rate, ou se dit réussi à tort, ou ne se relit pas : l'extinction ne la pose pas.
        for (relue, retire) in [(Some(Some("9")), false), (Some(Some("9")), true), (None, true)] {
            assert_eq!(jouer(&c, &[Some(Some("9")), relue], retire), (Suite::EnAttente(true), true, 1));
        }
        assert_eq!(jouer(&c, &[Some(Some("2"))], true), (Suite::Posee(v("2")), false, 0));
    }

    #[test]
    fn maj_002_un_statut_muet_n_est_pas_une_absence() {
        let c = controle(true);
        assert_eq!(jouer(&c, &[None], true), (Suite::EnAttente(false), true, 0));
        // Relue plus tard, la version étrangère est vue et part.
        assert_eq!(jouer(&c, &[Some(Some("9")), Some(None)], true).0, Suite::Ecartee(None));
        assert_eq!(jouer(&c, &[Some(None)], true), (Suite::Rien(None), false, 0));
    }
}

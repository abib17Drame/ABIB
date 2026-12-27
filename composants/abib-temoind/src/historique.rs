// SPDX-License-Identifier: GPL-3.0-or-later
//! Trente jours, par application, domaine et heure (TEM-006). Reste sur la machine.
use std::collections::BTreeMap;
use std::path::Path;

use rusqlite::{Connection, Result, params};

use crate::domaine::Application;

/// Ce qui attend un disque plein, au plus.
const ATTENTE: usize = 10_000;
const GARDE: i64 = 30 * 86_400;
const SCHEMA: &str = "
CREATE TABLE IF NOT EXISTS envois (compte INTEGER NOT NULL, application TEXT NOT NULL, domaine TEXT NOT NULL,
  heure INTEGER NOT NULL, octets INTEGER NOT NULL, PRIMARY KEY (compte, application, domaine, heure)) WITHOUT ROWID;
";

#[derive(Debug)]
pub(crate) struct Historique {
    base: Connection,
    /// Pas encore sur le disque : une écriture par minute suffit.
    attente: BTreeMap<(Application, String, i64), u64>,
}

fn signe(n: u64) -> i64 {
    i64::try_from(n).unwrap_or(i64::MAX)
}

impl Historique {
    pub(crate) fn ouvrir(fichier: &Path) -> Result<Self> {
        let base = Connection::open(fichier)?;
        base.pragma_update(None, "journal_mode", "WAL")?;
        base.pragma_update(None, "secure_delete", "ON")?;
        base.execute_batch(SCHEMA)?;
        Ok(Self { base, attente: BTreeMap::new() })
    }

    pub(crate) fn ajouter(&mut self, qui: &Application, domaine: String, maintenant: i64, octets: u64) {
        let heure = maintenant - maintenant.rem_euclid(3600);
        *self.attente.entry((qui.clone(), domaine, heure)).or_default() += octets;
    }

    /// Un disque plein n'arrête pas le compte. Ce qui attend reste borné.
    pub(crate) fn tenter(&mut self, maintenant: i64) -> Result<()> {
        let issue = self.ecrire(maintenant);
        if issue.is_err() && self.attente.len() > ATTENTE {
            self.attente.clear();
        }
        issue
    }

    pub(crate) fn ecrire(&mut self, maintenant: i64) -> Result<()> {
        if self.attente.is_empty() {
            return Ok(());
        }
        let lot = self.base.transaction()?;
        for ((qui, domaine, heure), octets) in &self.attente {
            lot.execute(
                "INSERT INTO envois VALUES (?1, ?2, ?3, ?4, ?5)
                 ON CONFLICT DO UPDATE SET octets = octets + excluded.octets",
                params![qui.compte, qui.cle, domaine, heure, signe(*octets)],
            )?;
        }
        lot.execute("DELETE FROM envois WHERE heure < ?1", [maintenant - GARDE])?;
        lot.commit()?;
        self.attente.clear();
        Ok(())
    }

    /// Ce que ce compte a envoyé depuis, par application. Le système est à tout le monde.
    pub(crate) fn depuis(
        &mut self,
        compte: u32,
        depuis: i64,
        maintenant: i64,
    ) -> Result<Vec<(Application, u64)>> {
        self.ecrire(maintenant)?;
        self.base
            .prepare_cached(
                "SELECT compte, application, SUM(octets) FROM envois WHERE compte IN (?1, 0) AND heure >= ?2
                 GROUP BY compte, application ORDER BY 3 DESC",
            )?
            .query_map(params![compte, depuis], |l| {
                let octets: i64 = l.get(2)?;
                Ok((Application { compte: l.get(0)?, cle: l.get(1)? }, octets.unsigned_abs()))
            })?
            .collect()
    }

    /// Domaine, octets, dernière heure.
    pub(crate) fn detail(
        &mut self,
        qui: &Application,
        depuis: i64,
        maintenant: i64,
    ) -> Result<Vec<(String, u64, i64)>> {
        self.ecrire(maintenant)?;
        self.base
            .prepare_cached(
                "SELECT domaine, SUM(octets), MAX(heure) FROM envois
                 WHERE (compte = ?1 OR (compte = 0 AND ?2 = ?4)) AND application = ?2 AND heure >= ?3 GROUP BY domaine ORDER BY 2 DESC LIMIT 200",
            )?
            .query_map(params![qui.compte, qui.cle, depuis, crate::domaine::SYSTEME], |l| {
                let octets: i64 = l.get(1)?;
                Ok((l.get(0)?, octets.unsigned_abs(), l.get(2)?))
            })?
            .collect()
    }

    /// Efface aussi le journal de la base (VIE-005).
    pub(crate) fn oublier(&mut self, compte: u32) -> Result<()> {
        self.attente.retain(|(qui, ..), _| qui.compte != compte && qui.compte != 0);
        self.base.execute("DELETE FROM envois WHERE compte IN (?1, 0)", [compte])?;
        self.base.execute_batch("VACUUM; PRAGMA wal_checkpoint(TRUNCATE);")
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used, reason = "essai")]
mod essais {
    use super::*;

    #[test]
    fn tem_006_le_trafic_sans_nom_d_un_compte_ne_se_lit_pas_d_un_autre() {
        let mut h = Historique::ouvrir(Path::new(":memory:")).unwrap();
        h.ajouter(&Application::sans_nom(1000), "medecin.exemple".into(), 3600, 7);
        h.ajouter(&Application::systeme(), "horloge.exemple".into(), 3600, 5);
        let mut lire = |compte| h.detail(&Application::sans_nom(compte), 0, 3600).unwrap();
        assert_eq!(lire(1001), [("horloge.exemple".into(), 5, 3600)]);
        assert_eq!(lire(1000).len(), 2);
    }

    #[test]
    fn vie_s3_chacun_lit_le_sien_et_l_oubli_ne_laisse_rien() {
        let dossier = std::env::temp_dir().join(format!("abib-temoin-{}", std::process::id()));
        std::fs::create_dir_all(&dossier).unwrap();
        let fichier = dossier.join("h.sqlite");
        let mut h = Historique::ouvrir(&fichier).unwrap();
        let (a, b) =
            (Application { compte: 1000, cle: "a".into() }, Application { compte: 1001, cle: "b".into() });
        let jour = 40 * 86_400;
        h.ajouter(&a, "vieux.exemple".into(), 0, 9);
        h.ajouter(&a, "secret.exemple".into(), jour, 700);
        h.ajouter(&a, "secret.exemple".into(), jour + 60, 300);
        h.ajouter(&b, "autre.exemple".into(), jour, 5);
        assert_eq!(h.depuis(1000, 0, jour).unwrap(), [(a.clone(), 1000)]);
        assert_eq!(h.detail(&a, 0, jour).unwrap(), [("secret.exemple".into(), 1000, jour)]);
        h.oublier(1000).unwrap();
        assert!(h.detail(&a, 0, jour).unwrap().is_empty());
        assert_eq!(h.depuis(1001, 0, jour).unwrap().len(), 1);
        for f in std::fs::read_dir(&dossier).unwrap().flatten() {
            let contenu = std::fs::read(f.path()).unwrap();
            assert!(!contenu.windows(6).any(|m| m == b"secret"), "{:?}", f.path());
        }
        std::fs::remove_dir_all(dossier).unwrap();
    }
}

// SPDX-License-Identifier: GPL-3.0-or-later
//! La base du Fil. Un point n'existe que s'il est ici.
use std::cell::RefCell;
use std::path::Path;
use std::time::{Duration, Instant};

use rusqlite::{Connection, OptionalExtension, Result, Row, params};

use crate::domaine::{Horodatage, Point};

#[derive(Debug)]
pub(crate) struct Base(Connection, RefCell<Vec<Cede>>);

/// Un nom vient de donner son histoire à un autre. S'il renaît tout de suite, ce n'était qu'une copie de secours :
/// beaucoup d'éditeurs renomment `doc` en `doc.bak`, puis écrivent un `doc` neuf (FIL-S1).
#[derive(Debug)]
struct Cede {
    nom: std::path::PathBuf,
    la: i64,
    points: Vec<String>,
    quand: Instant,
}

/// Le temps qu'un éditeur met à écrire le fichier neuf.
const RENAIT: Duration = Duration::from_secs(60);

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Trou {
    pub(crate) debut: Horodatage,
    pub(crate) fin: Horodatage,
    pub(crate) raison: String,
}

// Une version ajoute, ne renomme pas, ne supprime pas (STO-008).
const SCHEMA: &str = "
CREATE TABLE IF NOT EXISTS fichiers (id INTEGER PRIMARY KEY, chemin BLOB NOT NULL UNIQUE, prive INTEGER NOT NULL DEFAULT 0);
CREATE TABLE IF NOT EXISTS points (id TEXT PRIMARY KEY, fichier INTEGER NOT NULL REFERENCES fichiers(id),
  instant INTEGER NOT NULL, taille INTEGER NOT NULL, depart INTEGER NOT NULL, protege INTEGER NOT NULL DEFAULT 0);
CREATE INDEX IF NOT EXISTS points_par_fichier ON points (fichier, instant);
CREATE TABLE IF NOT EXISTS trous (debut INTEGER NOT NULL, fin INTEGER NOT NULL, raison TEXT NOT NULL);
CREATE TABLE IF NOT EXISTS vie (cle TEXT PRIMARY KEY, valeur TEXT NOT NULL);
";

pub(crate) type Recent = (std::path::PathBuf, Horodatage, Horodatage, i64);

fn point(ligne: &Row<'_>) -> Result<Point> {
    Ok(Point {
        id: ligne.get("id")?,
        fichier: ligne.get("fichier")?,
        instant: ligne.get("instant")?,
        taille: ligne.get("taille")?,
        depart: ligne.get("depart")?,
        protege: ligne.get("protege")?,
    })
}

fn octets(chemin: &Path) -> &[u8] {
    use std::os::unix::ffi::OsStrExt;
    chemin.as_os_str().as_bytes()
}

fn chemin(octets: Vec<u8>) -> std::path::PathBuf {
    use std::os::unix::ffi::OsStringExt;
    std::ffi::OsString::from_vec(octets).into()
}

impl Base {
    pub(crate) fn ouvrir(fichier: &Path) -> Result<Self> {
        let base = Connection::open(fichier)?;
        base.pragma_update(None, "journal_mode", "WAL")?;
        base.pragma_update(None, "foreign_keys", "ON")?;
        // « Oublier » efface vraiment les octets de la ligne (FIL-006).
        base.pragma_update(None, "secure_delete", "ON")?;
        base.execute_batch(SCHEMA)?;
        Ok(Self(base, RefCell::default()))
    }

    pub(crate) fn fichier(&self, chemin: &Path) -> Result<i64> {
        let neuf =
            self.0.execute("INSERT OR IGNORE INTO fichiers (chemin) VALUES (?1)", [octets(chemin)])? > 0;
        let ici =
            self.0.query_row("SELECT id FROM fichiers WHERE chemin = ?1", [octets(chemin)], |l| l.get(0))?;
        let mut cedes = self.1.borrow_mut();
        cedes.retain(|c| c.quand.elapsed() < RENAIT);
        if neuf && let Some(rang) = cedes.iter().rposition(|c| c.nom == chemin) {
            let cede = cedes.remove(rang);
            for id in &cede.points {
                let rendre = "UPDATE points SET fichier = ?1 WHERE id = ?2 AND fichier = ?3";
                self.0.execute(rendre, params![ici, id, cede.la])?;
            }
        }
        Ok(ici)
    }

    pub(crate) fn connu(&self, chemin: &Path) -> Result<Option<i64>> {
        self.0
            .query_row("SELECT id FROM fichiers WHERE chemin = ?1", [octets(chemin)], |l| l.get(0))
            .optional()
    }

    pub(crate) fn chemin(&self, fichier: i64) -> Result<Option<std::path::PathBuf>> {
        let lu = self.0.query_row("SELECT chemin FROM fichiers WHERE id = ?1", [fichier], |l| l.get(0));
        Ok(lu.optional()?.map(chemin))
    }

    pub(crate) fn prive(&self, chemin: &Path) -> Result<bool> {
        let lu =
            self.0.query_row("SELECT prive FROM fichiers WHERE chemin = ?1", [octets(chemin)], |l| l.get(0));
        Ok(lu.optional()?.unwrap_or(false))
    }

    pub(crate) fn interdire(&self, chemin: &Path) -> Result<()> {
        let fichier = self.fichier(chemin)?;
        self.0.execute("UPDATE fichiers SET prive = 1 WHERE id = ?1", [fichier])?;
        Ok(())
    }

    /// Un fichier renommé garde son histoire. Celle du fichier remplacé reste au même nom : les deux s'y suivent.
    pub(crate) fn renommer(&mut self, avant: &Path, apres: &Path) -> Result<()> {
        let Some(ancien) = self.connu(avant)? else { return Ok(()) };
        let Some(la) = self.connu(apres)? else {
            self.0
                .execute("UPDATE fichiers SET chemin = ?2 WHERE id = ?1", params![ancien, octets(apres)])?;
            return Ok(());
        };
        if self.prive(avant)? {
            // Le fichier qui prend ce nom maintenant est privé.
            return self.interdire(apres);
        }
        if la != ancien && !self.prive(apres)? {
            let points = self.points(ancien, i64::MIN, u32::MAX)?.into_iter().map(|p| p.id).collect();
            let lot = self.0.transaction()?;
            lot.execute("UPDATE points SET fichier = ?2 WHERE fichier = ?1", [ancien, la])?;
            lot.execute("DELETE FROM fichiers WHERE id = ?1", [ancien])?;
            lot.commit()?;
            self.1.get_mut().push(Cede { nom: avant.to_owned(), la, points, quand: Instant::now() });
        }
        Ok(())
    }

    /// Un nom sans état ni marque ne sert plus à rien : il ne reste pas non plus dans le journal de SQLite (FIL-006).
    pub(crate) fn nettoyer(&self) -> Result<()> {
        self.0
            .execute("DELETE FROM fichiers WHERE prive = 0 AND id NOT IN (SELECT fichier FROM points)", [])?;
        self.vider_le_journal()
    }

    pub(crate) fn vider_le_journal(&self) -> Result<()> {
        self.0.query_row("PRAGMA wal_checkpoint(TRUNCATE)", [], |_| Ok(()))
    }

    /// Toutes les notes dont la clé commence ainsi.
    pub(crate) fn notes(&self, debut: &str) -> Result<Vec<(String, String)>> {
        self.0
            .prepare("SELECT cle, valeur FROM vie WHERE substr(cle, 1, length(?1)) = ?1")?
            .query_map([debut], |l| Ok((l.get(0)?, l.get(1)?)))?
            .collect()
    }

    pub(crate) fn effacer_note(&self, cle: &str) -> Result<()> {
        self.0.execute("DELETE FROM vie WHERE cle = ?1", [cle])?;
        Ok(())
    }

    /// Un dossier renommé emmène l'histoire de tout ce qu'il contient.
    pub(crate) fn renommer_dossier(&mut self, avant: &Path, apres: &Path) -> Result<()> {
        let connus: Vec<std::path::PathBuf> = self
            .0
            .prepare("SELECT chemin FROM fichiers")?
            .query_map([], |l| l.get(0).map(chemin))?
            .collect::<Result<_>>()?;
        for ancien in connus {
            if let Ok(suite) = ancien.strip_prefix(avant) {
                self.renommer(&ancien, &apres.join(suite))?;
            }
        }
        Ok(())
    }

    /// Le trou en cours pour cette raison dure jusqu'à maintenant.
    pub(crate) fn prolonger(&self, raison: &str, debut: Horodatage, fin: Horodatage) -> Result<()> {
        let change = self.0.execute(
            "UPDATE trous SET fin = ?3 WHERE raison = ?1 AND debut = ?2",
            params![raison, debut, fin],
        )?;
        if change == 0 {
            self.trouer(&Trou { debut, fin, raison: raison.into() })?;
        }
        Ok(())
    }

    pub(crate) fn ajouter(&self, p: &Point) -> Result<()> {
        self.0.execute(
            "INSERT INTO points (id, fichier, instant, taille, depart, protege) VALUES (?1, ?2, ?3, ?4, ?5, ?6)",
            params![p.id, p.fichier, p.instant, p.taille, p.depart, p.protege],
        )?;
        Ok(())
    }

    pub(crate) fn retirer(&self, id: &str) -> Result<()> {
        self.0.execute("DELETE FROM points WHERE id = ?1", [id])?;
        Ok(())
    }

    pub(crate) fn point(&self, id: &str) -> Result<Option<Point>> {
        self.0.query_row("SELECT * FROM points WHERE id = ?1", [id], point).optional()
    }

    /// Du plus récent au plus ancien.
    pub(crate) fn points(&self, fichier: i64, depuis: Horodatage, limite: u32) -> Result<Vec<Point>> {
        self.0
            .prepare("SELECT * FROM points WHERE fichier = ?1 AND instant >= ?2 ORDER BY instant DESC, id DESC LIMIT ?3")?
            .query_map(params![fichier, depuis, limite], point)?
            .collect()
    }

    /// Chemin, plus récent, plus ancien, nombre de points de chaque document.
    pub(crate) fn recents(&self, limite: u32) -> Result<Vec<Recent>> {
        self.0
            .prepare(
                "SELECT chemin, MAX(instant), MIN(instant), COUNT(*) FROM points JOIN fichiers ON fichiers.id = fichier
                 GROUP BY fichier ORDER BY 2 DESC LIMIT ?1",
            )?
            .query_map([limite], |l| Ok((chemin(l.get(0)?), l.get(1)?, l.get(2)?, l.get(3)?)))?
            .collect()
    }

    pub(crate) fn tous(&self) -> Result<Vec<Point>> {
        self.0.prepare("SELECT * FROM points")?.query_map([], point)?.collect()
    }

    pub(crate) fn oublier(&mut self, fichier: i64, prive: bool) -> Result<()> {
        let lot = self.0.transaction()?;
        lot.execute("DELETE FROM points WHERE fichier = ?1", [fichier])?;
        if prive {
            lot.execute("UPDATE fichiers SET prive = 1 WHERE id = ?1", [fichier])?;
        } else {
            lot.execute("DELETE FROM fichiers WHERE id = ?1", [fichier])?;
        }
        lot.commit()
    }

    pub(crate) fn trouer(&self, t: &Trou) -> Result<()> {
        self.0.execute("INSERT INTO trous VALUES (?1, ?2, ?3)", params![t.debut, t.fin, t.raison])?;
        Ok(())
    }

    /// La suspension en cours finit maintenant.
    pub(crate) fn abreger(&self, maintenant: Horodatage) -> Result<()> {
        self.0.execute("UPDATE trous SET fin = ?1 WHERE raison = 'suspendu' AND fin > ?1", [maintenant])?;
        Ok(())
    }

    pub(crate) fn trous(&self, depuis: Horodatage) -> Result<Vec<Trou>> {
        self.0
            .prepare("SELECT debut, fin, raison FROM trous WHERE fin >= ?1 ORDER BY debut DESC")?
            .query_map([depuis], |l| Ok(Trou { debut: l.get(0)?, fin: l.get(1)?, raison: l.get(2)? }))?
            .collect()
    }

    pub(crate) fn noter(&self, cle: &str, valeur: &str) -> Result<()> {
        self.0.execute("INSERT OR REPLACE INTO vie VALUES (?1, ?2)", [cle, valeur])?;
        Ok(())
    }

    pub(crate) fn note(&self, cle: &str) -> Result<Option<String>> {
        self.0.query_row("SELECT valeur FROM vie WHERE cle = ?1", [cle], |l| l.get(0)).optional()
    }
}

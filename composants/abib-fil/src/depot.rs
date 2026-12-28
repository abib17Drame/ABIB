// SPDX-License-Identifier: GPL-3.0-or-later
//! Les points sur le disque : les prendre, les rendre, les oublier.
use std::collections::{BTreeSet, HashMap};
use std::fs::{self, DirBuilder, File, OpenOptions};
use std::io::{self, ErrorKind, Read};
use std::os::fd::AsRawFd;
use std::os::unix::fs::{DirBuilderExt, MetadataExt, OpenOptionsExt, PermissionsExt};
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant, SystemTime};

use rustix::fs::{CWD, OFlags, RenameFlags, renameat_with, statvfs};

use rustix::io::Errno;

use crate::base::{Base, Trou};
use crate::domaine::{self, Horodatage, JOUR, Point, SECONDE};
use crate::place;

/// Clone ou copie `source` dans `but`, ouvert vide. Btrfs partage les blocs : rien n'est recopié.
pub(crate) type Cloner = fn(&File, &File) -> io::Result<()>;

const COPIABLE: u64 = 16 << 20;
/// « Privé », écrit sur le fichier lui-même : la marque le suit quand on le renomme, même sans nous (FIL-006).
const MARQUE: &str = "user.abib.prive";
/// Deux écritures dans ce délai peuvent porter la même date : l'horloge des fichiers avance par sauts.
const GRAIN: Duration = Duration::from_millis(20);
const RETARD_DU_NOYAU: i64 = 20_000;
const RETARD: Duration = Duration::from_secs(1);

pub(crate) fn cloner(source: &File, but: &File) -> io::Result<()> {
    match rustix::fs::ioctl_ficlone(but, source) {
        // Un document rangé hors de Btrfs : un petit fichier se copie, un gros laisserait la machine lente.
        Err(Errno::OPNOTSUPP | Errno::XDEV | Errno::INVAL | Errno::NOTTY)
            if source.metadata()?.len() <= COPIABLE =>
        {
            let (mut de, mut vers) = (source, but);
            io::copy(&mut de, &mut vers).map(drop)
        }
        issue => Ok(issue?),
    }
}

/// Une restauration commencée : le nom du provisoire, le point voulu, le point d'avant.
const EN_COURS: &str = "restauration";

/// Une note par restauration : la suivante n'oublie pas celle qui attend encore.
fn en_cours(marque: &str) -> String {
    format!("{EN_COURS}:{marque}")
}

#[derive(Debug)]
pub(crate) enum Echec {
    Disque(io::Error),
    Base(rusqlite::Error),
    PointInconnu,
    /// Une application a le fichier ouvert (FIL-004).
    Ouvert,
    /// Pas de place pour garder l'état actuel (FIL-001).
    Place,
}

impl From<io::Error> for Echec {
    fn from(e: io::Error) -> Self {
        if e.kind() == ErrorKind::StorageFull { Self::Place } else { Self::Disque(e) }
    }
}

impl From<rusqlite::Error> for Echec {
    fn from(e: rusqlite::Error) -> Self {
        Self::Base(e)
    }
}

/// Un fichier remplacé, gardé ouvert un moment. Une application arrêtée en pleine ouverture peut encore y écrire.
struct Retire {
    source: File,
    fichier: i64,
    dernier: String,
    depuis: Instant,
}

pub(crate) struct Depot {
    pub(crate) base: Base,
    racine: PathBuf,
    cloner: Cloner,
    horloge: fn() -> Horodatage,
    pub(crate) taille_max: u64,
    /// Quand a commencé le groupe d'enregistrements en cours de chaque fichier.
    groupes: HashMap<i64, Horodatage>,
    retires: Vec<Retire>,
}

const ALPHABET: &[u8; 32] = b"0123456789ABCDEFGHJKMNPQRSTVWXYZ";

/// ULID : trié par le temps, impossible à deviner.
fn ulid(instant: Horodatage) -> io::Result<String> {
    let mut hasard = [0_u8; 10];
    rustix::rand::getrandom(&mut hasard, rustix::rand::GetRandomFlags::empty())?;
    let millisecondes = u128::from(u64::try_from(instant / 1000).unwrap_or(0) & 0xFFFF_FFFF_FFFF);
    let valeur = hasard.iter().fold(millisecondes, |v, o| v << 8 | u128::from(*o));
    let lettre = |i: u32| {
        let rang = usize::try_from(valeur >> (5 * i) & 31).unwrap_or(0);
        char::from(ALPHABET.get(rang).copied().unwrap_or(b'0'))
    };
    Ok((0..26).rev().map(lettre).collect())
}

/// Un autre programme du compte tient-il ce fichier ?
fn vu_ouvert(cible: &fs::Metadata) -> bool {
    let nous = std::process::id().to_string();
    fs::read_dir("/proc").into_iter().flatten().flatten().any(|p| {
        let nom = p.file_name();
        let numero = nom.to_string_lossy();
        numero.bytes().all(|c| c.is_ascii_digit())
            && numero != nous
            && fs::read_dir(p.path().join("fd"))
                .into_iter()
                .flatten()
                .flatten()
                .filter_map(|d| fs::metadata(d.path()).ok())
                .any(|m| m.ino() == cible.ino() && m.dev() == cible.dev())
    })
}

/// Les mêmes octets ?
pub(crate) fn identiques(a: &Path, b: &Path) -> io::Result<bool> {
    let (mut a, mut b) = (io::BufReader::new(File::open(a)?), io::BufReader::new(File::open(b)?));
    let (mut x, mut y) = (vec![0; 65_536], vec![0; 65_536]);
    loop {
        let n = a.read(&mut x)?;
        if n == 0 {
            return Ok(b.read(&mut y)? == 0);
        }
        let Some(autant) = y.get_mut(..n) else { return Ok(false) };
        if b.read_exact(autant).is_err() || x.get(..n) != Some(&*autant) {
            return Ok(false);
        }
    }
}

/// Plus aucun programme ne le tient, et aucun ne vient de le lâcher.
fn libre(cible: &fs::Metadata) -> bool {
    !vu_ouvert(cible) && {
        std::thread::sleep(Duration::from_millis(5));
        !vu_ouvert(cible)
    }
}

/// Ouvert par un autre programme, et pour de bon. Un programme qui démarre tient un instant nos fichiers : on regarde
/// deux fois avant de refuser une restauration.
fn ouvert(cible: &fs::Metadata) -> bool {
    vu_ouvert(cible) && {
        std::thread::sleep(std::time::Duration::from_millis(50));
        vu_ouvert(cible)
    }
}

/// Ce qui change quand on écrit dans un fichier. Pas la date d'état : l'échange de noms la change aussi.
fn trace(m: &fs::Metadata) -> (i64, i64, u64) {
    (m.mtime(), m.mtime_nsec(), m.len())
}

/// Écrit à l'instant : une écriture de plus pourrait garder la même date.
fn frais(m: &fs::Metadata, vers: SystemTime) -> bool {
    let Ok(date) = m.modified() else { return true };
    let ecart = vers.duration_since(date).unwrap_or_else(|e| e.duration());
    ecart < GRAIN
}

/// Leur valeur change d'un processeur à l'autre : jamais de nombre écrit ici.
fn drapeaux(voulus: OFlags) -> i32 {
    i32::try_from(voulus.bits()).unwrap_or(0)
}

/// Un document, pas ce vers quoi un lien mène (FIL-006). Un tube ne fait pas attendre.
fn ouvrir_sans_lien(chemin: &Path) -> io::Result<File> {
    OpenOptions::new().read(true).custom_flags(drapeaux(OFlags::NOFOLLOW | OFlags::NONBLOCK)).open(chemin)
}

/// Un seul Fil par dossier : un second prendrait une capture en cours pour un reste, et l'effacerait (FIL-001).
pub(crate) fn verrouiller(racine: &Path) -> io::Result<File> {
    match DirBuilder::new().mode(0o700).create(racine) {
        Err(e) if e.kind() != ErrorKind::AlreadyExists => return Err(e),
        _ => {}
    }
    let mut options = OpenOptions::new();
    options.write(true).create(true).truncate(false).mode(0o600).custom_flags(drapeaux(OFlags::NOFOLLOW));
    let verrou = options.open(racine.join("verrou"))?;
    rustix::fs::flock(&verrou, rustix::fs::FlockOperation::NonBlockingLockExclusive)?;
    Ok(verrou)
}

fn marque(fichier: &File) -> bool {
    rustix::fs::fgetxattr(fichier, MARQUE, &mut [0_u8; 1]).is_ok()
}

/// Un support qui ne sait pas porter la marque garde celle de la base, au nom du fichier.
fn marquer(fichier: &File) {
    #[expect(clippy::let_underscore_must_use, reason = "la marque de la base suffit alors")]
    let _ = rustix::fs::fsetxattr(fichier, MARQUE, b"1", rustix::fs::XattrFlags::empty());
}

impl Depot {
    pub(crate) fn ouvrir(
        racine: PathBuf,
        cloner: Cloner,
        horloge: fn() -> Horodatage,
    ) -> Result<Self, Echec> {
        for dossier in [&racine, &racine.join("points")] {
            match DirBuilder::new().mode(0o700).create(dossier) {
                Err(e) if e.kind() != ErrorKind::AlreadyExists => return Err(e.into()),
                _ => {}
            }
        }
        // Le dossier commun est ouvert à tous les comptes : un autre a pu créer le nôtre avant nous (ADR-021).
        let etat = fs::symlink_metadata(&racine)?;
        let nous = rustix::process::getuid().as_raw();
        if !etat.is_dir() || etat.uid() != nous || etat.permissions().mode() & 0o077 != 0 {
            return Err(Echec::Disque(ErrorKind::PermissionDenied.into()));
        }
        let base = Base::ouvrir(&racine.join("fil.sqlite"))?;
        let depot = Self {
            base,
            racine,
            cloner,
            horloge,
            taille_max: 200_000_000,
            groupes: HashMap::new(),
            retires: Vec::new(),
        };
        depot.verifier(|c| fs::symlink_metadata(c).map(|m| m.len()))?;
        // Un reste que l'on ne sait pas ranger se garde pour la fois d'après : les autres documents continuent (ARC-004).
        if let Err(e) = depot.achever() {
            crate::sauvegarde::journal(&format!("restauration coupée, non achevée : {e:?}"));
        }
        Ok(depot)
    }

    pub(crate) fn maintenant(&self) -> Horodatage {
        (self.horloge)()
    }

    pub(crate) fn du_point(&self, id: &str) -> PathBuf {
        self.racine.join("points").join(id)
    }

    /// Après une coupure : un point sans ses octets n'est pas un point, un clone sans ligne ne sert à rien.
    ///
    /// Un disque qui répond mal n'est pas un point perdu : on ne sait pas, donc on n'efface rien (C1).
    pub(crate) fn verifier(&self, taille: impl Fn(&Path) -> io::Result<u64>) -> Result<(), Echec> {
        let mut connus = BTreeSet::new();
        let mut doute = false;
        for p in self.base.tous()? {
            match taille(&self.du_point(&p.id)) {
                Ok(n) if i64::try_from(n) == Ok(p.taille) => {
                    connus.insert(p.id);
                }
                Err(e) if e.kind() != ErrorKind::NotFound => doute = true,
                _ => {
                    self.base.retirer(&p.id)?;
                    self.base.trouer(&Trou { debut: p.instant, fin: p.instant, raison: "coupure".into() })?;
                }
            }
        }
        if doute {
            crate::sauvegarde::journal("des états du Fil ne se lisent pas : rien n'est effacé");
            return Ok(());
        }
        for entree in fs::read_dir(self.racine.join("points"))?.flatten() {
            if !connus.contains(&*entree.file_name().to_string_lossy()) {
                fs::remove_file(entree.path())?;
            }
        }
        Ok(())
    }

    fn prendre(&self, source: &File, taille: u64, fichier: i64, protege: bool) -> Result<Point, Echec> {
        let instant = self.maintenant();
        let id = ulid(instant)?;
        let chemin = self.du_point(&id);
        let but = OpenOptions::new().write(true).create_new(true).mode(0o600).open(&chemin)?;
        // La ligne en base promet ces octets : ils sont sur le disque avant elle, et leur nom aussi (FIL-001).
        let pose = (self.cloner)(source, &but)
            .and_then(|()| but.sync_all())
            .and_then(|()| File::open(self.racine.join("points"))?.sync_all());
        if let Err(e) = pose {
            abib_etat::oter(chemin);
            return Err(e.into());
        }
        let taille = but.metadata().map_or(taille, |m| m.len());
        let point = Point {
            id,
            fichier,
            instant,
            taille: i64::try_from(taille).unwrap_or(i64::MAX),
            depart: self.base.points(fichier, i64::MIN, 1)?.is_empty(),
            protege: if protege { instant + JOUR } else { 0 },
        };
        self.base.ajouter(&point)?;
        Ok(point)
    }

    /// Rend `None` si le fichier n'est pas suivi, ou n'a pas changé depuis son dernier point.
    pub(crate) fn capturer(&mut self, chemin: &Path) -> Result<Option<Point>, Echec> {
        // Sans suivre un lien : il mènerait hors des dossiers suivis.
        let Ok(source) = ouvrir_sans_lien(chemin) else { return Ok(None) };
        let etat = source.metadata()?;
        let nom = chemin.file_name().unwrap_or_default().to_string_lossy();
        if !etat.is_file() || etat.len() > self.taille_max || domaine::ignore(&nom) {
            return Ok(None);
        }
        match (self.base.prive(chemin)?, marque(&source)) {
            (false, false) => {}
            (connu, porte) => {
                // Renommé, ou réécrit par une application qui pose un fichier neuf : l'autre marque manquait.
                if !connu {
                    self.base.interdire(chemin)?;
                }
                if !porte {
                    marquer(&source);
                }
                return Ok(None);
            }
        }
        let fichier = self.base.fichier(chemin)?;
        let dernier = self.base.points(fichier, i64::MIN, 1)?.into_iter().next();
        if let Some(d) = &dernier
            && i64::try_from(etat.len()) == Ok(d.taille)
            && etat.mtime() * SECONDE + etat.mtime_nsec() / 1000 < d.instant
        {
            // Une archive ou un déplacement pose un autre fichier avec sa vieille date. Seule l'heure du changement,
            // que personne ne choisit, le trahit : alors le contenu décide.
            // L'horloge des fichiers avance par sauts, un peu derrière la nôtre.
            let touche = etat.ctime() * SECONDE + etat.ctime_nsec() / 1000 + RETARD_DU_NOYAU >= d.instant;
            let ici = PathBuf::from(format!("/proc/self/fd/{}", source.as_raw_fd()));
            if !touche || identiques(&ici, &self.du_point(&d.id)).unwrap_or(false) {
                return Ok(None);
            }
        }
        let point = self.prendre(&source, etat.len(), fichier, false)?;
        // Le neuf est confirmé avant que l'ancien parte.
        let debut = |d: &Point| self.groupes.get(&fichier).copied().unwrap_or(d.instant);
        if let Some(d) = dernier.filter(|d| domaine::remplace(d, debut(d), point.instant)) {
            self.effacer(&d.id)?;
        } else {
            self.groupes.insert(fichier, point.instant);
        }
        Ok(Some(point))
    }

    fn effacer(&self, id: &str) -> Result<(), Echec> {
        self.base.retirer(id)?;
        self.jeter(id)
    }

    pub(crate) fn oublier(&mut self, chemin: &Path, prive: bool) -> Result<(), Echec> {
        let fichier = if prive { Some(self.base.fichier(chemin)?) } else { self.base.connu(chemin)? };
        if let Some(ouvert) = prive.then(|| ouvrir_sans_lien(chemin).ok()).flatten() {
            marquer(&ouvert);
        }
        if let Some(fichier) = fichier {
            let mut premiere = Ok(());
            // Un clone déjà absent, ou un échec, ne protège pas les suivants.
            for point in self.base.points(fichier, i64::MIN, u32::MAX)? {
                premiere = premiere.and(self.jeter(&point.id));
            }
            // Les contenus d'abord : tant qu'un seul reste, sa ligne aussi, et recommencer le retrouve.
            premiere?;
            self.base.oublier(fichier, prive)?;
        }
        // Même quand la ligne est déjà partie : un disque plein a pu garder le nom dans le journal.
        Ok(self.base.vider_le_journal()?)
    }

    fn jeter(&self, id: &str) -> Result<(), Echec> {
        match fs::remove_file(self.du_point(id)) {
            Err(e) if e.kind() != ErrorKind::NotFound => Err(e.into()),
            _ => Ok(()),
        }
    }

    pub(crate) fn oublier_un(&mut self, id: &str) -> Result<(), Echec> {
        self.trouver(id)?;
        self.effacer(id)
    }

    /// Prépare le contenu d'un point dans un fichier neuf, à côté de la cible.
    fn poser(&self, point: &Point, but: &Path) -> Result<(), Echec> {
        let source = File::open(self.du_point(&point.id))?;
        let neuf = OpenOptions::new().write(true).create_new(true).mode(0o600).open(but)?;
        (self.cloner)(&source, &neuf)?;
        neuf.sync_all()?;
        Ok(())
    }

    fn trouver(&self, id: &str) -> Result<(Point, PathBuf), Echec> {
        let point = self.base.point(id)?.ok_or(Echec::PointInconnu)?;
        let chemin = self.base.chemin(point.fichier)?.ok_or(Echec::PointInconnu)?;
        Ok((point, chemin))
    }

    /// Une restauration coupée laisse un fichier caché à côté du document. Ce que l'on a déjà en point s'enlève ; le
    /// reste est un travail, et se montre.
    fn achever(&self) -> Result<(), Echec> {
        let mut premiere = Ok(());
        for (cle, note) in self.base.notes(EN_COURS)? {
            premiere = premiere.and(self.achever_une(&cle, &note));
        }
        premiere
    }

    fn achever_une(&self, cle: &str, note: &str) -> Result<(), Echec> {
        let mots: Vec<&str> = note.split(' ').collect();
        let [marque, voulu, avant] = mots.as_slice() else { return Ok(self.base.effacer_note(cle)?) };
        if let Ok((_, chemin)) = self.trouver(voulu) {
            let provisoire = chemin.with_file_name(format!(".abib-{marque}"));
            if let Ok(etat) = fs::symlink_metadata(&provisoire) {
                if !etat.is_file() || !libre(&etat) {
                    return Ok(());
                }
                let connu = [voulu, avant]
                    .into_iter()
                    .any(|p| identiques(&provisoire, &self.du_point(p)).unwrap_or(false));
                if connu {
                    fs::remove_file(&provisoire)?;
                } else {
                    self.montrer(marque, &provisoire, &chemin)?;
                }
            }
        }
        Ok(self.base.effacer_note(cle)?)
    }

    /// Un travail caché prend un nom visible, à côté du document.
    fn montrer(&self, id: &str, provisoire: &Path, chemin: &Path) -> Result<(), Echec> {
        let nom = chemin.file_name().unwrap_or_default().to_string_lossy();
        // Un nom a 255 octets au plus : trop long, il se coupe par le début et garde son extension.
        let trop = (id.len() + 1 + nom.len()).saturating_sub(255);
        let debut = (trop..=nom.len()).find(|i| nom.is_char_boundary(*i)).unwrap_or(nom.len());
        let but = chemin.with_file_name(format!("{id} {}", nom.get(debut..).unwrap_or_default()));
        Ok(renameat_with(CWD, provisoire, CWD, &but, RenameFlags::NOREPLACE).map_err(io::Error::from)?)
    }

    /// Remplace le fichier par un état passé. L'état actuel devient un point protégé un jour. Rend ce point.
    pub(crate) fn restaurer(&mut self, id: &str) -> Result<Option<Point>, Echec> {
        self.relever()?;
        let (point, chemin) = self.trouver(id)?;
        let marque = ulid(self.maintenant())?;
        let provisoire = chemin.with_file_name(format!(".abib-{marque}"));
        let issue = self.remplacer(&point, &chemin, &provisoire, &marque);
        if fs::symlink_metadata(&provisoire).is_err() {
            self.base.effacer_note(&en_cours(&marque))?;
        }
        issue
    }

    fn remplacer(
        &mut self,
        point: &Point,
        chemin: &Path,
        provisoire: &Path,
        numero: &str,
    ) -> Result<Option<Point>, Echec> {
        let id = &point.id;
        let actuel = match ouvrir_sans_lien(chemin) {
            Ok(actuel) => Some(actuel),
            Err(e) if e.kind() == ErrorKind::NotFound => None,
            // Un lien, ou un fichier qui se refuse : on ne remplace pas ce que l'on ne peut pas garder.
            Err(e) => return Err(e.into()),
        };
        let Some(actuel) = actuel else {
            self.base.noter(&en_cours(numero), &format!("{numero} {id} {id}"))?;
            self.poser(point, provisoire)?;
            // Effacé depuis : s'il est revenu entre-temps, on n'écrase rien.
            let issue = renameat_with(CWD, provisoire, CWD, chemin, RenameFlags::NOREPLACE);
            if let Err(e) = issue {
                fs::remove_file(provisoire)?;
                return Err(io::Error::from(e).into());
            }
            return Ok(None);
        };
        let etat = actuel.metadata()?;
        // Garder l'état d'avant mettrait un secret dans le Fil (FIL-006).
        if !etat.is_file() || self.base.prive(chemin)? || marque(&actuel) {
            return Err(Echec::Disque(ErrorKind::PermissionDenied.into()));
        }
        if ouvert(&etat) {
            return Err(Echec::Ouvert);
        }
        let doute = frais(&etat, SystemTime::now());
        let avant = self.prendre(&actuel, etat.len(), point.fichier, true)?;
        self.base.noter(&en_cours(numero), &format!("{numero} {id} {}", avant.id))?;
        let pose = self.poser(point, provisoire).and_then(|()| {
            fs::set_permissions(provisoire, etat.permissions())?;
            // Une seule opération : personne ne voit jamais le document absent ou tronqué (FIL-011).
            Ok(renameat_with(CWD, provisoire, CWD, chemin, RenameFlags::EXCHANGE).map_err(io::Error::from)?)
        });
        if let Err(e) = pose {
            abib_etat::oter(provisoire);
            return Err(e);
        }
        // L'ancien fichier est maintenant à la place du provisoire. Une écriture arrivée entre-temps y est.
        match self.recueillir(provisoire, &etat, doute, &avant) {
            Ok(retire) => self.retires.push(retire),
            Err(e) => {
                self.defaire(point, provisoire, chemin)?;
                return Err(e);
            }
        }
        fs::remove_file(provisoire)?;
        if let Some(dossier) = chemin.parent() {
            File::open(dossier)?.sync_all()?;
        }
        Ok(Some(avant))
    }

    /// Le fichier retiré n'a plus de nom que nous. Dès que personne ne le tient, son contenu ne bouge plus : s'il a
    /// changé depuis le point « avant », il devient un point à son tour (FIL-011).
    fn recueillir(
        &self,
        retire: &Path,
        etat: &fs::Metadata,
        doute: bool,
        avant: &Point,
    ) -> Result<Retire, Echec> {
        for _ in 0..100 {
            let ouvert = File::open(retire)?;
            if libre(&ouvert.metadata()?) {
                // Lu après la dernière fermeture, jamais avant.
                let m = ouvert.metadata()?;
                let change = doute || trace(&m) != trace(etat);
                let neuf = change.then(|| self.prendre(&ouvert, m.len(), avant.fichier, true)).transpose()?;
                let dernier = neuf.map_or_else(|| avant.id.clone(), |p| p.id);
                return Ok(Retire {
                    source: ouvert,
                    fichier: avant.fichier,
                    dernier,
                    depuis: Instant::now(),
                });
            }
            std::thread::sleep(GRAIN);
        }
        Err(Echec::Ouvert)
    }

    /// Une seconde plus tard, une ouverture commencée avant l'échange est finie. Ce qu'elle a écrit devient un point.
    pub(crate) fn relever(&mut self) -> Result<(), Echec> {
        let (murs, verts): (Vec<_>, Vec<_>) =
            std::mem::take(&mut self.retires).into_iter().partition(|r| r.depuis.elapsed() >= RETARD);
        self.retires = verts;
        let mut premiere = Ok(());
        for r in murs {
            let chemin = PathBuf::from(format!("/proc/self/fd/{}", r.source.as_raw_fd()));
            // Un point oublié ou purgé entre-temps ne se compare plus : la personne l'a voulu.
            if identiques(&chemin, &self.du_point(&r.dernier)).is_ok_and(|b| !b) {
                let taille = r.source.metadata().map_or(0, |m| m.len());
                premiere = premiere.and(self.prendre(&r.source, taille, r.fichier, true).map(drop));
            }
        }
        premiere
    }

    /// Une application écrit encore dans le fichier retiré : il reprend sa place, comme si l'on n'avait rien fait.
    fn defaire(&self, point: &Point, provisoire: &Path, chemin: &Path) -> Result<(), Echec> {
        renameat_with(CWD, provisoire, CWD, chemin, RenameFlags::EXCHANGE).map_err(io::Error::from)?;
        // Quelqu'un a déjà écrit dans l'état restauré : ce travail reste, sous un nom visible.
        if identiques(provisoire, &self.du_point(&point.id))? {
            fs::remove_file(provisoire)?;
        } else {
            self.montrer(&point.id, provisoire, chemin)?;
        }
        Ok(())
    }

    /// Une copie datée à côté. L'original n'est pas touché.
    pub(crate) fn copier(&self, id: &str, date: &str) -> Result<PathBuf, Echec> {
        let (point, chemin) = self.trouver(id)?;
        // Un nom a 255 octets au plus. La date et le numéro en prennent.
        let souche = chemin.file_stem().unwrap_or_default().to_string_lossy();
        let reste = chemin.extension().map_or(0, |e| e.len() + 1) + date.len() + " () 99".len();
        let court = (0..=souche.len().min(255_usize.saturating_sub(reste))).rev();
        let court = court.into_iter().find(|i| souche.is_char_boundary(*i)).unwrap_or(0);
        let souche = souche.get(..court).unwrap_or_default();
        let suffixe = chemin.extension().map(|e| format!(".{}", e.to_string_lossy())).unwrap_or_default();
        for n in 1..100 {
            let numero = if n == 1 { String::new() } else { format!(" {n}") };
            let but = chemin.with_file_name(format!("{souche} ({date}){numero}{suffixe}"));
            match self.poser(&point, &but) {
                Err(Echec::Disque(e)) if e.kind() == ErrorKind::AlreadyExists => {}
                Err(e) => {
                    abib_etat::oter(&but);
                    return Err(e);
                }
                Ok(()) => return Ok(but),
            }
        }
        Err(Echec::Disque(ErrorKind::AlreadyExists.into()))
    }

    /// Retire ce que l'âge condamne. Rend le nombre.
    pub(crate) fn purger(&mut self) -> Result<usize, Echec> {
        let maintenant = self.maintenant();
        let mut tous = self.base.tous()?;
        tous.sort_by_key(|p| p.fichier);
        let mut partis = 0;
        for lot in tous.chunk_by(|a, b| a.fichier == b.fichier) {
            for id in domaine::a_purger(lot, maintenant) {
                self.effacer(&id)?;
                partis += 1;
            }
        }
        self.base.nettoyer()?;
        Ok(partis)
    }

    /// Ce qui manque au disque pour que la machine respire (STO-002).
    pub(crate) fn manque(&self) -> Result<u64, Echec> {
        let place = statvfs(&self.racine).map_err(io::Error::from)?;
        Ok(domaine::manque(place.f_bavail * place.f_frsize, place.f_blocks * place.f_frsize))
    }

    /// Rend `manque` octets, les plus anciens états d'abord. Un état dont les blocs servent encore ailleurs reste :
    /// l'effacer ne rendrait rien (C1).
    pub(crate) fn degager(&mut self, manque: u64, mesure: &place::Mesure) -> Result<usize, Echec> {
        if manque == 0 { Ok(0) } else { self.sacrifier(mesure, |pris| pris.saturating_sub(manque)) }
    }

    /// Sans mesure, on ne sait pas ce qu'un état rendrait : peu à la fois, les plus anciens.
    pub(crate) fn degager_a_tatons(&mut self) -> Result<usize, Echec> {
        const PEU: usize = 20;
        let mut ordre = self.base.tous()?;
        domaine::ordre_de_sacrifice(&mut ordre, self.maintenant());
        ordre.truncate(PEU);
        for p in &ordre {
            self.effacer(&p.id)?;
        }
        Ok(ordre.len())
    }

    /// La part du disque laissée au Fil, en pour cent (FIL-009).
    pub(crate) fn part(&self) -> Result<u32, Echec> {
        Ok(self.base.note("part")?.and_then(|v| v.parse().ok()).unwrap_or(domaine::PART))
    }

    /// La taille du disque qui porte le Fil.
    pub(crate) fn disque(&self) -> Result<u64, Echec> {
        let disque = statvfs(&self.racine).map_err(io::Error::from)?;
        Ok(disque.f_blocks * disque.f_frsize)
    }

    /// Rend les plus anciens points au-delà de la part choisie. La mesure dure : elle se fait avant, sans tenir le
    /// verrou, pour qu'un enregistrement n'attende pas. Un point né depuis n'a pas de mesure, et reste.
    pub(crate) fn plafonner(&mut self, disque: u64, mesure: &place::Mesure) -> Result<usize, Echec> {
        let plafond = disque.saturating_mul(u64::from(self.part()?)) / 100;
        self.sacrifier(mesure, |_| plafond)
    }

    /// `plafond` reçoit les octets pris aujourd'hui.
    fn sacrifier(
        &mut self,
        mesure: &place::Mesure,
        plafond: impl FnOnce(u64) -> u64,
    ) -> Result<usize, Echec> {
        let maintenant = self.maintenant();
        let mut ordre = self.base.tous()?;
        let proteges: Vec<_> =
            ordre.iter().filter(|p| p.protege > maintenant).map(|p| self.du_point(&p.id)).collect();
        domaine::ordre_de_sacrifice(&mut ordre, maintenant);
        let chemins: Vec<_> = ordre.iter().map(|p| self.du_point(&p.id)).collect();
        let tous = proteges.iter().chain(&chemins).filter_map(|p| mesure.points.get(p));
        let plafond = plafond(place::cumul(tous, &mesure.documents));
        let partent = place::de_trop(&chemins, &proteges, &mesure.points, &mesure.documents, plafond);
        for p in ordre.iter().filter(|p| partent.contains(self.du_point(&p.id).as_path())) {
            self.effacer(&p.id)?;
        }
        Ok(partent.len())
    }

    /// Les fichiers des points, puis les documents dont ils viennent : leur mesure se fait sans tenir le verrou.
    pub(crate) fn tous(&self) -> Result<(Vec<PathBuf>, Vec<PathBuf>), Echec> {
        let points = self.base.tous()?;
        let fichiers: BTreeSet<i64> = points.iter().map(|p| p.fichier).collect();
        let mut documents = Vec::new();
        for fichier in fichiers {
            let chemin = self.base.chemin(fichier)?;
            documents.extend(chemin.filter(|c| fs::symlink_metadata(c).is_ok_and(|m| m.is_file())));
        }
        Ok((points.iter().map(|p| self.du_point(&p.id)).collect(), documents))
    }
}

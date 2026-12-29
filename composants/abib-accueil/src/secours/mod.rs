// SPDX-License-Identifier: GPL-3.0-or-later
//! Le Secours (SEC). Tous les disques sont verrouillés en lecture seule. Une action qui écrit n'ouvre que ce qu'elle
//! change, le temps de le changer, et l'écran l'a décrite avant (SEC-001).
mod copie;
pub(crate) mod demarrage;
mod garder;
pub(crate) mod outils;

use std::fs::{DirBuilder, File, read_dir, read_to_string};
use std::io::{BufRead, BufReader, Read, Write};
use std::os::unix::fs::{DirBuilderExt, MetadataExt};
use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::{Duration, Instant};

use abib_disques::secours::{
    Bilan, Constat, Demande, Ouvert, Reponse, Volume, Vue, cle_tapee, nom_pareil, regarder,
};
use serde_json::Value;

use self::copie::{Arret, Copie};
use self::outils::{deja_dit, dev, faire, lancer, tenter, verrouiller};
use crate::{domaine, installation, journal, kickstart};

const LIEU: &str = "/run/abib-secours";
const CLAIR: &str = "abib-secours";
/// Présent sur la clé d'installation, une fois son empreinte vérifiée.
/// Les marques d'`abib-support`, une fois la clé relue en entier.
const SUPPORT_SAIN: &str = "/run/abib-support-sain";
const SUPPORT_ABIME: &str = "/run/abib-support-abime";
/// Sur la clé, et nulle part ailleurs.
const SUPPORT: &str = "/run/initramfs/live/abib.sha256";
/// La relecture d'`abib-support.service` a la même limite.
const RELECTURE: Duration = Duration::from_secs(20 * 60);

type Issue<T> = Result<T, &'static str>;

fn mount() -> Command {
    Command::new("/usr/bin/mount")
}

fn dire(reponse: &Reponse) -> bool {
    let mut sortie = std::io::stdout();
    serde_json::to_string(reponse)
        .is_ok_and(|t| writeln!(sortie, "{t}").and_then(|()| sortie.flush()).is_ok())
}

/// Démonté quand il sort de portée, même sur une erreur.
pub(crate) struct Montage(pub(crate) PathBuf);

impl Montage {
    pub(crate) fn nouveau(source: &str, nom: &str, options: &str) -> Option<Self> {
        let point = Path::new(LIEU).join(nom);
        // À root seul : les documents se montent ici.
        DirBuilder::new().recursive(true).mode(0o700).create(&point).ok()?;
        let ici = point.to_str()?;
        faire(mount(), &["-o", options, source, ici]).ok()?;
        Some(Self(point))
    }
}

impl Montage {
    /// Tout est écrit et le disque est rendu. Une panne ici se dit, avec `perdu` : « fait » serait faux (C12).
    fn finir(self, perdu: &'static str) -> Issue<()> {
        let point = self.0.to_str().ok_or("rate")?;
        faire(Command::new("/usr/bin/sync"), &["--file-system", point]).map_err(deja_dit(perdu))?;
        faire(Command::new("/usr/bin/umount"), &["--recursive", point])
            .map_err(deja_dit("rate-pas-rendu"))?;
        std::mem::forget(self);
        Ok(())
    }
}

impl Drop for Montage {
    fn drop(&mut self) {
        tenter(Command::new("/usr/bin/sync"), &[]);
        if let Some(point) = self.0.to_str() {
            tenter(Command::new("/usr/bin/umount"), &["--recursive", point]);
        }
    }
}

/// Une partition rendue inscriptible, reverrouillée quand on a fini.
struct Ecriture(Vec<String>);

impl Ecriture {
    fn ouvrir(noyaux: &[&str]) -> Issue<Self> {
        let ici = Self(noyaux.iter().map(|n| (*n).to_owned()).collect());
        for n in &ici.0 {
            verrouiller(n, false)?;
        }
        Ok(ici)
    }
}

impl Ecriture {
    /// Reverrouille, et le dit si le noyau refuse. Les autres sont reverrouillées quand même.
    fn finir(mut self) -> Issue<()> {
        let noyaux = std::mem::take(&mut self.0);
        noyaux.iter().rev().map(|n| verrouiller(n, true)).fold(Ok(()), Result::and)
    }
}

impl Drop for Ecriture {
    fn drop(&mut self) {
        for n in self.0.iter().rev() {
            #[expect(clippy::let_underscore_must_use, reason = "la panne est déjà au journal")]
            let _ = verrouiller(n, true);
        }
    }
}

/// Une partition du disque malade.
#[derive(Clone, Debug, PartialEq, Eq)]
struct Part {
    noyau: String,
    numero: u32,
    genre: String,
    partuuid: String,
    format: String,
    uuid: String,
    etiquette: String,
    debut: u64,
    taille: u64,
}

const MIO: u64 = 1 << 20;
/// Comme `kickstart.rs` la demande.
const TAILLE_BOOT: u64 = 2048 * MIO;

/// Dans notre coffre, avant de refaire la partition de démarrage : son `PARTUUID`, qui survit au formatage, puis les
/// `UUID` qu'elle a portés pour nous.
const NOTEE: &str = "abib-demarrage";

/// Les `UUID` de `/boot` que dit un `fstab`.
fn demarrages(fstab: &str) -> impl Iterator<Item = &str> {
    let siennes = fstab.lines().filter_map(|l| {
        let mut mots = l.split_whitespace();
        let source = mots.next()?.strip_prefix("UUID=")?;
        (mots.next()? == "/boot").then(|| source.trim_matches('"'))
    });
    siennes.filter(|u| !u.is_empty())
}

/// Ceux du neuf et de l'ancien : coupée juste après la pose, seul le neuf dit vrai.
fn fstabs(lieu: &Path) -> String {
    let [(neuf, ancien), _] = PAIRES;
    let lire = |nom| read_to_string(deploiement(&lieu.join(nom))?.join("etc/fstab")).ok();
    [neuf, ancien].into_iter().filter_map(lire).collect::<Vec<_>>().join("\n")
}

/// Ce menu lance-t-il ce système ? Après une réinstallation ratée, `/boot` a été refaite pour un autre : même quand les
/// deux ont le même noyau, l'ancien attend une partition qui n'existe plus.
fn demarre(systeme: &Path, boot: &Path, uuid: &str) -> bool {
    let fstab = read_to_string(systeme.join("etc/fstab")).unwrap_or_default();
    // `racine/ostree/deploy/default/deploy/<système>` : la racine est cinq étages plus haut.
    let racine = systeme.ancestors().nth(5);
    racine.is_some() && demarrages(&fstab).any(|u| u == uuid) && demarrage::demarrable(boot, racine)
}

/// La partition de démarrage de ce système, et d'aucun autre : un voisin chiffré a aussi la sienne, du même nom (INS-009).
/// Le système dit laquelle. Puis la note d'une réinstallation coupée, si la partition est vide, porte encore le nom
/// provisoire, ou un `UUID` à nous : un autre système a pu la prendre depuis. Sans l'un ni l'autre, elle n'est sûre que seule avec notre
/// coffre sur le disque. On ne devine jamais entre deux.
fn boot_de<'a>(parts: &'a [Part], coffre: &str, fstab: &str, notee: &str) -> Option<&'a Part> {
    let dite = demarrages(fstab).find_map(|u| parts.iter().find(|p| p.uuid == u));
    let mut note = notee.lines().map(str::trim).filter(|l| !l.is_empty());
    let (notee, connues) = (note.next().unwrap_or_default(), note.collect::<Vec<_>>());
    let en_cours = |p: &Part| {
        p.format.is_empty() || p.etiquette == kickstart::REFAITE || connues.contains(&p.uuid.as_str())
    };
    dite.or_else(|| parts.iter().find(|p| !notee.is_empty() && p.partuuid == notee && en_cours(p))).or_else(
        || {
            let autres: Vec<&Part> = parts.iter().filter(|p| p.genre != ESP && p.noyau != coffre).collect();
            let coffre = parts.iter().find(|p| p.noyau == coffre)?;
            let [seule] = autres.as_slice() else { return None };
            let ecart = coffre.debut.checked_sub(seule.debut.saturating_add(seule.taille))?;
            let sure = ecart <= 2 * MIO
                && seule.taille.abs_diff(TAILLE_BOOT) <= 2 * MIO
                && ["", "ext4"].contains(&seule.format.as_str());
            sure.then_some(*seule)
        },
    )
}

fn parts(json: &str) -> Option<Vec<Part>> {
    let lu: Value = serde_json::from_str(json).ok()?;
    let texte = |v: &Value, c: &str| v.get(c).and_then(Value::as_str).unwrap_or_default().to_owned();
    let nombre = |v: &Value, c: &str| v.get(c).and_then(Value::as_u64).unwrap_or(0);
    let enfants = lu.get("blockdevices")?.get(0)?.get("children")?.as_array()?;
    let numero = |v: &Value| {
        let n = v.get("partn")?;
        n.as_u64().and_then(|n| u32::try_from(n).ok()).or_else(|| n.as_str()?.parse().ok())
    };
    Some(
        enfants
            .iter()
            .map(|v| Part {
                noyau: texte(v, "name"),
                numero: numero(v).unwrap_or(0),
                genre: texte(v, "parttype"),
                partuuid: texte(v, "partuuid"),
                format: texte(v, "fstype"),
                uuid: texte(v, "uuid"),
                etiquette: texte(v, "label"),
                // `lsblk` compte les débuts en secteurs de 512 octets, quel que soit le disque.
                debut: nombre(v, "start").saturating_mul(512),
                taille: nombre(v, "size"),
            })
            .collect(),
    )
}

const ESP: &str = "c12a7328-f81f-11d2-ba4b-00a0c93ec93b";

struct Malade {
    volume: Volume,
    clair: String,
    /// La racine de Btrfs. Absente : l'arborescence ne se monte plus.
    racine: Option<Montage>,
    abime: bool,
}

#[derive(Default)]
struct Secours {
    malade: Option<Malade>,
}

impl Malade {
    fn homes(&self) -> Option<PathBuf> {
        Some(self.racine.as_ref()?.0.join("home"))
    }

    /// Le dossier du système le plus récent, dans `ostree`.
    fn systeme(&self) -> Option<PathBuf> {
        let lieu = &self.racine.as_ref()?.0;
        vrai_systeme(lieu)
    }

    fn parts(&self) -> Issue<Vec<Part>> {
        let disque = dev(&self.volume.disque).ok_or("rate")?;
        let colonnes =
            ["-J", "-b", "-o", "NAME,PARTN,PARTTYPE,PARTUUID,FSTYPE,UUID,LABEL,START,SIZE", &disque];
        faire(Command::new("/usr/bin/lsblk"), &colonnes).ok().and_then(|t| parts(&t)).ok_or("rate")
    }

    fn boot(&self) -> Issue<Part> {
        let lieu = self.racine.as_ref().map(|r| r.0.as_path());
        let fstab = lieu.map(fstabs).unwrap_or_default();
        let note =
            self.racine.as_ref().and_then(|r| read_to_string(r.0.join(NOTEE)).ok()).unwrap_or_default();
        boot_de(&self.parts()?, &self.volume.noyau, &fstab, &note).cloned().ok_or("rate-boot")
    }

    fn esp(&self) -> Issue<Part> {
        self.parts()?.into_iter().find(|p| p.genre == ESP).ok_or("rate-esp")
    }

    /// Un autre système démarre-t-il par le même dossier ? Lu sans rien écrire, avant toute action (INS-009).
    fn libre(&self) -> Issue<demarrage::Libre> {
        let (boot, esp) = (self.boot()?, dev(&self.esp()?.noyau).ok_or("rate")?);
        let lieu = Montage::nouveau(&esp, "esp", "ro,nosuid,nodev,noexec").ok_or("rate-esp")?;
        demarrage::libre(&lieu.0, &boot.uuid, &demarrage::present)
    }

    /// `noload` : sans rejouer le journal d'ext4.
    fn lire_boot(&self) -> Option<Montage> {
        Montage::nouveau(&dev(&self.boot().ok()?.noyau)?, "boot", "ro,noload,nosuid,nodev,noexec")
    }

    fn demarrable(&self) -> bool {
        let (Ok(part), Some(boot)) = (self.boot(), self.lire_boot()) else { return false };
        match (&self.racine, self.systeme()) {
            // L'arborescence ne se lit plus : seul le menu peut encore répondre.
            (None, _) => demarrage::demarrable(&boot.0, None),
            (_, None) => false,
            (_, Some(systeme)) => demarre(&systeme, &boot.0, &part.uuid),
        }
    }

    fn comptes(&self) -> Vec<String> {
        let entrees = self.homes().and_then(|h| read_dir(h).ok()).into_iter().flatten().flatten();
        let personne = |e: &std::fs::DirEntry| e.metadata().is_ok_and(|m| m.is_dir() && m.uid() >= 1000);
        let mut noms: Vec<String> =
            entrees.filter(personne).filter_map(|e| e.file_name().into_string().ok()).collect();
        noms.sort_unstable();
        noms
    }

    /// Vrai si ce secret ouvre bien le disque (SEC-005).
    fn prouver(&self, secret: &str) -> bool {
        dev(&self.volume.noyau).is_some_and(|p| ouvrir_luks(&p, secret, None).is_ok())
    }
}

/// Ce que `btrfs restore` a le droit de sortir. Aucun compte : ils ne se lisent plus, et l'écran a prévenu que tout vient.
fn fouille(comptes: &[String]) -> Issue<String> {
    let simple = |c: &String| {
        !c.is_empty() && c.chars().all(|l| l.is_ascii_alphanumeric() || matches!(l, '-' | '_' | '.'))
    };
    if comptes.is_empty() {
        return Ok("^/(|home(|/.*))$".into());
    }
    if !comptes.iter().all(simple) {
        return Err("rate");
    }
    Ok(format!("^/(|home(|/({})(|/.*)))$", comptes.join("|").replace('.', "[.]")))
}

fn deploiement(racine: &Path) -> Option<PathBuf> {
    let dossiers = read_dir(racine.join("ostree/deploy/default/deploy")).ok()?.flatten();
    dossiers
        .map(|e| e.path())
        .filter(|p| p.join("etc/passwd").exists())
        .max_by_key(|p| p.join("etc").metadata().and_then(|m| m.modified()).ok())
}

/// On essaie une phrase, pas la puce : inscrite, elle s'en mêlerait avant.
pub(crate) const SANS_PUCE: &str = "--disable-external-tokens";

/// `nom` : le volume clair à créer. Sans nom, la phrase est seulement essayée.
pub(crate) fn ouvrir_luks(partition: &str, secret: &str, nom: Option<&str>) -> Issue<()> {
    let essayer = |secret: &str| {
        let mut arguments = vec!["open", "--readonly", SANS_PUCE, "--key-file", "-"];
        match nom {
            Some(nom) => arguments.extend([partition, nom]),
            None => arguments.extend(["--test-passphrase", partition]),
        }
        lancer(Command::new("/usr/sbin/cryptsetup"), &arguments, secret)
    };
    let mut issue = essayer(secret);
    if issue == Err(Some(2))
        && let Some(cle) = cle_tapee(secret)
    {
        issue = essayer(&cle);
    }
    match issue {
        Ok(_) => Ok(()),
        Err(Some(2)) => Err("rate-phrase"),
        // L'en-tête ne se lit plus : sans lui, personne ne peut rien déchiffrer. On le dit.
        Err(_) => Err("rate-entete"),
    }
}

/// Du plus sûr au plus tolérant. Les sommes de contrôle restent exigées : un fichier faux ne passe jamais pour bon.
fn monter(clair: &str) -> (Option<Montage>, bool) {
    let source = format!("/dev/mapper/{clair}");
    let sur = "ro,nosuid,nodev,noexec,subvolid=5";
    let essais = [
        (format!("{sur},rescue=nologreplay"), false),
        // Déjà monté par le système en marche : les options de secours sont celles du premier montage.
        (sur.to_owned(), false),
        (format!("{sur},rescue=nologreplay:usebackuproot:ignorebadroots"), true),
    ];
    for (options, abime) in essais {
        if let Some(m) = Montage::nouveau(&source, "systeme", &options) {
            return (Some(m), abime);
        }
    }
    (None, true)
}

/// Le disque d'arrivée refuse-t-il encore un peu de données ?
fn sans_place(dossier: &Path) -> bool {
    let Ok((essai, mut fichier)) = abib_etat::a_cote(dossier, "place") else { return false };
    let issue = fichier.write_all(&vec![1; 1 << 20]).and_then(|()| fichier.sync_all());
    abib_etat::oter(essai);
    issue.is_err_and(|e| copie::plein(&e))
}

impl Secours {
    fn malade(&self) -> Issue<&Malade> {
        self.malade.as_ref().ok_or("rate-ferme")
    }

    fn regarder() -> Issue<Vue> {
        let mut vue = regarder().map_err(|e| {
            journal(&format!("lsblk : {e}"));
            "rate"
        })?;
        vue.cle = Path::new(SUPPORT).exists() && !Path::new(SUPPORT_ABIME).exists();
        // Avant même d'ouvrir : à partir d'ici, rien ne peut écrire sur ces disques (SEC-009).
        for v in &vue.volumes {
            for n in [&v.disque, &v.noyau] {
                verrouiller(n, true)?;
            }
            if v.clair.is_some() {
                continue;
            }
            let dossier = Path::new("/sys/class/block").join(&v.disque);
            for e in read_dir(dossier).into_iter().flatten().flatten() {
                let nom = e.file_name().to_string_lossy().into_owned();
                if nom.starts_with(&v.disque) {
                    verrouiller(&nom, true)?;
                }
            }
        }
        Ok(vue)
    }

    fn fermer(&mut self) {
        if let Some(m) = self.malade.take() {
            drop(m.racine);
            if m.clair == CLAIR {
                tenter(Command::new("/usr/sbin/cryptsetup"), &["close", CLAIR]);
            }
        }
    }

    fn ouvrir(&mut self, noyau: &str, secret: &str) -> Issue<Ouvert> {
        self.fermer();
        let volume = Self::regarder()?.volumes.into_iter().find(|v| v.noyau == noyau).ok_or("rate-parti")?;
        let clair = match &volume.clair {
            // Ouvert au démarrage, avec la phrase.
            Some(clair) => clair.clone(),
            None => {
                ouvrir_luks(&dev(noyau).ok_or("rate")?, secret, Some(CLAIR))?;
                CLAIR.to_owned()
            }
        };
        let (racine, abime) = monter(&clair);
        let malade = Malade { volume, clair, racine, abime };
        let versions = malade.lire_boot().map(|b| demarrage::versions(&b.0)).unwrap_or_default();
        let numero = |i: usize| versions.get(i).map(|e| demarrage::numero(&e.titre));
        let ouvert = Ouvert {
            comptes: malade.comptes(),
            version: numero(0),
            precedente: numero(1),
            abime: malade.abime,
        };
        self.malade = Some(malade);
        Ok(ouvert)
    }

    fn verifier(&self) -> Issue<Vec<Constat>> {
        let m = self.malade()?;
        let mut constats = Vec::new();
        dire(&Reponse::Etape("verif-disque".into(), None));
        let disque = dev(&m.volume.disque).ok_or("rate")?;
        // Bit 3 du code de fin : le disque lui-même annonce sa panne. Un disque muet n'est pas accusé.
        if let Err(Some(code)) = faire(Command::new("/usr/sbin/smartctl"), &["--health", &disque])
            && code & 8 != 0
        {
            constats.push(Constat::DisqueMourant);
        }
        dire(&Reponse::Etape("verif-fichiers".into(), None));
        let clair = format!("/dev/mapper/{}", m.clair);
        let lu = faire(Command::new("/usr/sbin/btrfs"), &["check", "--readonly", "--force", &clair]);
        if m.abime || lu.is_err() {
            constats.push(Constat::Arborescence);
        }
        dire(&Reponse::Etape("verif-demarrage".into(), None));
        // Sans système lisible, à côté d'un autre, rien ne dit où il démarre : l'arborescence est déjà un constat.
        let boot = (m.racine.is_none() && m.boot().is_err()) || m.demarrable();
        let esp = m
            .esp()
            .ok()
            .and_then(|p| Montage::nouveau(&dev(&p.noyau)?, "esp", "ro,nosuid,nodev,noexec"))
            .is_some_and(|p| {
                let mut dossiers = read_dir(p.0.join("EFI")).into_iter().flatten().flatten();
                dossiers.any(|d| d.path().join("shimx64.efi").exists() && d.path().join("grub.cfg").exists())
            });
        if !(boot && esp) {
            constats.push(Constat::Demarrage);
        }
        if let Some(r) = &m.racine
            && let Ok(v) = rustix::fs::statvfs(&r.0)
            && v.f_bavail.saturating_mul(100) < v.f_blocks
        {
            constats.push(Constat::Plein);
        }
        if constats.is_empty() {
            constats.push(Constat::Sain);
        }
        Ok(constats)
    }

    fn sortie(vers: &str, malade: &str) -> Issue<(Ecriture, Montage, String)> {
        let sortie = regarder()
            .ok()
            .and_then(|v| v.sorties_hors(malade).into_iter().find(|s| s.id == vers).cloned())
            .ok_or("rate-sortie")?;
        let chemin = dev(&sortie.noyau).ok_or("rate")?;
        let parent = faire(Command::new("/usr/bin/lsblk"), &["-ndo", "PKNAME", &chemin]).unwrap_or_default();
        let parent = parent.trim();
        let ici = sortie.noyau.as_str();
        let noyaux = if parent.is_empty() { vec![ici] } else { vec![parent, ici] };
        let ecriture = Ecriture::ouvrir(&noyaux)?;
        let montage = Montage::nouveau(&chemin, "sortie", "rw,nosuid,nodev,noexec").ok_or("rate-sortie")?;
        let date = faire(Command::new("/usr/bin/date"), &["+%Y-%m-%d %Hh%M"]).unwrap_or_default();
        Ok((ecriture, montage, date.trim().to_owned()))
    }

    fn copier(&self, comptes: &[String], vers: &str) -> Issue<Reponse> {
        let m = self.malade()?;
        let presents = m.comptes();
        if comptes.is_empty() && !presents.is_empty() {
            return Err("copier-personne");
        }
        let (ecriture, montage, date) = Self::sortie(vers, &m.volume.disque)?;
        let nom = format!("ABIB, documents du {date}");
        let arrivee = montage.0.join(&nom);
        DirBuilder::new().create(&arrivee).map_err(|e| {
            journal(&format!("arrivée : {e}"));
            "rate-sortie"
        })?;
        let mut dernier = Instant::now();
        let mut suivi = |fichiers, octets| {
            // Un écran parti ne répond plus : on s'arrête, sans laisser un fichier à moitié.
            if dernier.elapsed() < Duration::from_millis(250) {
                return true;
            }
            dernier = Instant::now();
            dire(&Reponse::Avance(fichiers, octets))
        };
        let mut copie = Copie::nouvelle(&arrivee, &mut suivi)
            .map_err(crate::perdu("liste des illisibles", "rate-sortie"))?;
        copie.bilan.etendue_inconnue = m.abime;
        if let Some(homes) = m.homes().filter(|h| h.is_dir()) {
            for compte in comptes.iter().filter(|c| presents.contains(c)) {
                match copie.compte(&homes.join(compte), compte) {
                    Ok(()) => {}
                    Err(Arret::Plein) => {
                        copie.bilan.plein = true;
                        break;
                    }
                    Err(Arret::Parti) => return Err("rate-arrete"),
                }
            }
        } else {
            copie.bilan.etendue_inconnue = true;
            drop(copie);
            let bilan = Self::fouiller(m, comptes, &arrivee, nom)?;
            montage.finir("rate-pas-ecrit").and(ecriture.finir())?;
            return Ok(Reponse::Copie(bilan));
        }
        let mut bilan = copie.finie();
        if bilan.illisibles == 0 && bilan.incomplets == 0 {
            abib_etat::oter(arrivee.join("Fichiers illisibles.txt"));
        }
        bilan.dossier = nom;
        montage.finir("rate-pas-ecrit").and(ecriture.finir())?;
        Ok(Reponse::Copie(bilan))
    }

    /// L'arborescence ne se monte plus : `btrfs restore` suit les restes d'arbre et sort ce qu'il retrouve.
    fn fouiller(m: &Malade, comptes: &[String], arrivee: &Path, nom: String) -> Issue<Bilan> {
        dire(&Reponse::Etape("copie-fouille".into(), None));
        let (source, vers) = (format!("/dev/mapper/{}", m.clair), arrivee.to_str().ok_or("rate")?);
        let arguments = ["restore", "--ignore-errors", "--path-regex", &fouille(comptes)?, &source, vers];
        tenter(Command::new("/usr/sbin/btrfs"), &arguments);
        // Le programme peut continuer après une écriture refusée, et finir sans se plaindre : le disque le dit mieux.
        let plein = sans_place(arrivee);
        let mut bilan = Bilan { dossier: nom, etendue_inconnue: true, plein, ..Bilan::default() };
        let mut reste = vec![arrivee.join("home")];
        while let Some(ici) = reste.pop() {
            for e in read_dir(ici).into_iter().flatten().flatten() {
                match e.metadata() {
                    Ok(m) if m.is_dir() => reste.push(e.path()),
                    Ok(m) => {
                        bilan.fichiers = bilan.fichiers.saturating_add(1);
                        bilan.octets = bilan.octets.saturating_add(m.len());
                    }
                    Err(_) => {}
                }
            }
        }
        if bilan.fichiers == 0 { Err("rate-rien") } else { Ok(bilan) }
    }

    fn precedente(&self) -> Issue<()> {
        let m = self.malade()?;
        let boot = m.boot()?;
        let ecriture = Ecriture::ouvrir(&[&m.volume.disque, &boot.noyau])?;
        let montage = Montage::nouveau(&dev(&boot.noyau).ok_or("rate")?, "boot", "rw,nosuid,nodev,noexec")
            .ok_or("rate-boot")?;
        demarrage::precedente(&montage.0)?;
        montage.finir("rate-ecriture").and(ecriture.finir())
    }

    fn reparer(&self) -> Issue<()> {
        let m = self.malade()?;
        let systeme = m.systeme().ok_or("rate-reserve")?;
        let (boot, esp) = (m.boot()?, m.esp()?);
        // Sans versions à démarrer, remettre les fichiers de l'ESP ne réparerait rien.
        if !m.demarrable() {
            return Err("rate-boot");
        }
        let libre = m.libre()?;
        let ecriture = Ecriture::ouvrir(&[&m.volume.disque, &esp.noyau])?;
        let programme = {
            let montage = Montage::nouveau(&dev(&esp.noyau).ok_or("rate")?, "esp", "rw,nosuid,nodev,noexec")
                .ok_or("rate-esp")?;
            let programme = demarrage::esp(&systeme, &montage.0, &boot.uuid, &libre)?;
            montage.finir("rate-ecriture")?;
            programme
        };
        let disque = dev(&m.volume.disque).ok_or("rate")?;
        demarrage::micrologiciel(&disque, esp.numero, &esp.partuuid, &programme)?;
        ecriture.finir()
    }

    /// Efface les clés : sans elles, le contenu chiffré n'est plus que du bruit. Une seconde, tout le disque.
    fn effacer(&mut self, secret: &str, recopie: &str) -> Issue<()> {
        let m = self.malade()?;
        if !nom_pareil(recopie, &m.volume.nom) {
            return Err("refus-recopie");
        }
        if !m.prouver(secret) {
            return Err("rate-phrase");
        }
        let (disque, noyau) = (m.volume.disque.clone(), m.volume.noyau.clone());
        self.fermer();
        let _ecriture = Ecriture::ouvrir(&[&disque, &noyau])?;
        let partition = dev(&noyau).ok_or("rate")?;
        journal(&format!("effacement demandé de {partition}"));
        faire(Command::new("/usr/sbin/cryptsetup"), &["erase", "--batch-mode", &partition])
            .and_then(|_| faire(Command::new("/usr/sbin/wipefs"), &["--all", &partition]))
            .and_then(|_| faire(Command::new("/usr/bin/sync"), &[]))
            .map_err(deja_dit("rate-ecriture"))?;
        // `lsblk` lit le carnet d'udev. Sans attendre, l'écran montrerait encore le disque effacé.
        let relire = ["trigger", "--settle", "--action=change", &partition];
        tenter(Command::new("/usr/bin/udevadm"), &relire);
        Ok(())
    }

    fn rapport(&self, vers: &str, constats: Option<&[Constat]>) -> Issue<()> {
        let m = self.malade()?;
        let (ecriture, montage, date) = Self::sortie(vers, &m.volume.disque)?;
        // Ni nom, ni compte, ni numéro de série, ni chemin de fichier (SEC-007).
        let boot = m.lire_boot().map(|b| demarrage::versions(&b.0)).unwrap_or_default();
        let versions: Vec<String> = boot.iter().map(|e| demarrage::numero(&e.titre)).collect();
        let memoire = read_to_string("/proc/meminfo").unwrap_or_default();
        let noyau =
            faire(Command::new("/usr/bin/dmesg"), &["--level", "err,crit,alert,emerg"]).unwrap_or_default();
        let erreurs: Vec<&str> =
            noyau.lines().filter(|l| l.contains("I/O error, dev") || l.contains("critical medium")).collect();
        // Jamais examiné, il n'est ni sain ni malade.
        let constats = constats.map_or_else(|| "pas d'examen".to_owned(), |c| format!("{c:?}"));
        let texte = format!(
            "ABIB {date}\nDisque : {} ({} octets)\nVersions : {}\nConstats : {constats}\n{}\n\n{}\n",
            m.volume.nom,
            m.volume.taille,
            versions.join(", "),
            memoire.lines().next().unwrap_or_default(),
            erreurs.join("\n")
        );
        demarrage::poser(&montage.0.join(format!("ABIB, rapport du {date}.txt")), texte.as_bytes())
            .map_err(crate::perdu("rapport", "rate-sortie"))?;
        montage.finir("rate-pas-ecrit").and(ecriture.finir())
    }

    /// Un système neuf autour des mêmes documents. Les anciens sous-volumes partent en dernier.
    fn reinstaller(&mut self, secret: &str, langue: &str, clavier: &str) -> Issue<()> {
        if !Path::new(SUPPORT).exists() {
            return Err("refus-cle");
        }
        let m = self.malade()?;
        if !m.prouver(secret) {
            return Err("rate-phrase");
        }
        if m.abime {
            return Err("refus-abime");
        }
        dire(&Reponse::Etape("support".into(), None));
        attendre_support(Path::new(SUPPORT_SAIN), Path::new(SUPPORT_ABIME), RELECTURE)?;
        #[expect(clippy::map_err_ignore, reason = "`boot` a déjà choisi sa phrase, celle-ci dit quoi faire")]
        let (boot, esp) = (m.boot().map_err(|_| "refus-boot")?, m.esp()?);
        let libre = m.libre()?;
        let demarrait = m.demarrable();
        let v = &m.volume;
        let texte = kickstart::reinstaller(&v.disque, &esp.noyau, &boot.noyau, &v.noyau, langue, clavier)
            .ok_or("rate")?;
        m.systeme().ok_or("refus-abime")?;
        let comptes = m.comptes();
        let mut dernier = Instant::now();
        let mut compter = |n: u64| {
            if dernier.elapsed() > Duration::from_millis(250) {
                dernier = Instant::now();
                dire(&Reponse::Avance(n, 0));
            }
        };
        let illisible = |e: std::io::Error| {
            journal(&format!("empreintes : {e}"));
            "refus-abime"
        };
        dire(&Reponse::Etape("garder-avant".into(), None));
        let avant = garder::prouver(&m.homes().ok_or("refus-abime")?, &mut compter).map_err(illisible)?;
        journal(&format!("{} fichiers personnels à garder", avant.fichiers));

        let (disque, noyau) = (m.volume.disque.clone(), m.volume.noyau.clone());
        self.fermer();
        let _ecriture = Ecriture::ouvrir(&[&disque, &boot.noyau, &esp.noyau, &noyau])?;
        let partition = dev(&noyau).ok_or("rate")?;
        let bon = if ouvrir_luks(&partition, secret, None).is_ok() { Some(secret.to_owned()) } else { None };
        let cle = cle_tapee(secret).filter(|c| {
            lancer(
                Command::new("/usr/sbin/cryptsetup"),
                &["open", "--test-passphrase", SANS_PUCE, "--key-file", "-", &partition],
                c,
            )
            .is_ok()
        });
        let bon = cle.or(bon).ok_or("rate-phrase")?;
        let coffre = Coffre { noyau, partition, secret: bon, boot, esp: esp.noyau.clone(), demarrait, libre };
        let issue = Self::remplacer(&texte, avant, &comptes, &coffre);
        degager(&coffre.noyau);
        issue
    }

    fn remplacer(texte: &str, avant: garder::Preuve, comptes: &[String], coffre: &Coffre) -> Issue<()> {
        let ouvrir = |nom: String| {
            let source = format!("/dev/mapper/{nom}");
            Montage::nouveau(&source, "systeme", "rw,nosuid,nodev,noexec,subvolid=5").ok_or("rate-ecriture")
        };
        let anciens = {
            let m = ouvrir(coffre.ouvrir()?)?;
            finir_la_pose(&m.0, comptes, &jeter).map_err(ecriture)?;
            // Un compte illisible arrête tout ici, avant la première écriture (C1).
            let anciens = identites(&vrai_systeme(&m.0).ok_or("refus-abime")?).map_err(|e| {
                journal(&format!("comptes d'avant : {e}"));
                "refus-abime"
            })?;
            if coffre.demarrait {
                garder_le_demarrage(&m.0, &coffre.boot)?;
            }
            noter_et_ecarter(&m.0, &coffre.boot, &jeter).map_err(ecriture)?;
            anciens
        };
        // Anaconda rouvre le coffre sous son propre nom, celui que le système neuf attendra.
        degager(&coffre.noyau);
        let pose = installation::poser_systeme(texte, (&coffre.secret, ""), &mut |cle, part| {
            #[allow(clippy::cast_possible_truncation, reason = "une barre d'avancement")]
            dire(&Reponse::Etape(cle.into(), part.map(|p| p as f32)));
        });
        degager(&coffre.noyau);
        let m = ouvrir(coffre.ouvrir()?)?;
        if pose.is_err() {
            // L'ancien système reprend sa place, et son démarrage. Les documents n'ont pas été touchés.
            let place = revenir(&m.0, &jeter).map_err(ecriture);
            let demarre = rendre_le_demarrage(&m.0, coffre);
            return Err(if place.and(demarre).is_ok() { "rate-reinstaller" } else { "rate-retour" });
        }
        // Dès ici, la machine démarre sur le neuf. L'ancien attend, tant que les documents ne sont pas prouvés.
        demarrage::poser(&m.0.join(POSEE), A_PROUVER.as_bytes()).map_err(ecriture)?;
        dire(&Reponse::Etape("garder-apres".into(), None));
        let apres = garder::prouver(&m.0.join("home"), &mut |_| {}).map_err(|e| {
            journal(&format!("empreintes : {e}"));
            "rate-preuve"
        })?;
        journal(&format!("{} fichiers personnels gardés, identiques : {}", apres.fichiers, apres == avant));
        if apres != avant {
            return Err("rate-preuve");
        }
        demarrage::poser(&m.0.join(POSEE), b"").map_err(ecriture)?;
        let neuf = deploiement(&m.0.join("racine")).ok_or("rate-comptes")?;
        remettre(&neuf, comptes, &anciens).map_err(|e| {
            journal(&format!("comptes : {e}"));
            "rate-comptes"
        })?;
        // Un compte qui n'est pas revenu n'ouvre plus ce disque (CPT-013). Raté, la prochaine création de compte finit.
        let reste = read_to_string(neuf.join("etc/passwd"))
            .map_err(crate::perdu("comptes revenus", "rate-comptes"))
            .and_then(|passwd| {
                crate::comptes::retirer_les_absents(&coffre.partition, &domaine::comptes(&passwd))
            });
        if let Err(cle) = reste {
            journal(&format!("phrases des comptes absents : {cle}"));
        }
        oublier(&m.0, &jeter).map_err(ecriture)
    }
}

/// Le disque chiffré qu'on réinstalle, et ce qui l'ouvre.
struct Coffre {
    noyau: String,
    partition: String,
    secret: String,
    /// Notre partition de démarrage, qu'Anaconda va refaire.
    boot: Part,
    esp: String,
    /// Le système d'avant savait démarrer : il doit le savoir encore si la pose échoue.
    demarrait: bool,
    /// Sans cette preuve, rien ne se réinstalle.
    libre: demarrage::Libre,
}

impl Coffre {
    /// Le nom sous lequel il est ouvert. Encore tenu par quelqu'un, il sert tel quel : c'est le même disque.
    fn ouvrir(&self) -> Issue<String> {
        if let Some(nom) = noms_ouverts(&self.noyau).into_iter().next() {
            return Ok(nom);
        }
        let arguments = ["open", SANS_PUCE, "--key-file", "-", &self.partition, CLAIR];
        lancer(Command::new("/usr/sbin/cryptsetup"), &arguments, &self.secret)
            .map_err(deja_dit("rate-ecriture"))?;
        Ok(CLAIR.to_owned())
    }
}

/// Les montages de la cible d'Anaconda, le plus récent d'abord.
fn montes(table: &str) -> Vec<String> {
    let points = table.lines().filter_map(|l| l.split(' ').nth(4));
    let mut a_nous: Vec<String> = points
        .filter(|p| ["/mnt/sysroot", "/mnt/sysimage"].iter().any(|c| Path::new(p).starts_with(c)))
        .map(Into::into)
        .collect();
    a_nous.reverse();
    a_nous
}

/// Démonte la cible d'Anaconda et referme le coffre, sous tous les noms qu'on lui a donnés.
fn degager(noyau: &str) {
    // `umount --recursive` abandonne en route : ces montages se copient l'un l'autre, en défaire un en défait deux.
    for _ in 0..5 {
        let reste = montes(&read_to_string("/proc/self/mountinfo").unwrap_or_default());
        if reste.is_empty() {
            break;
        }
        for point in reste {
            tenter(Command::new("/usr/bin/umount"), &[&point]);
        }
    }
    for nom in noms_ouverts(noyau) {
        tenter(Command::new("/usr/sbin/cryptsetup"), &["close", &nom]);
    }
}

/// Sous quels noms ce coffre est ouvert en ce moment.
fn noms_ouverts(noyau: &str) -> Vec<String> {
    let tenants = Path::new("/sys/class/block").join(noyau).join("holders");
    let noms = read_dir(tenants).into_iter().flatten().flatten();
    noms.filter_map(|t| Some(read_to_string(t.path().join("dm/name")).ok()?.trim().to_owned())).collect()
}

/// La clé se relit en entier avant toute écriture (INS-008). Cela prend quelques minutes après le démarrage.
fn attendre_support(sain: &Path, abime: &Path, limite: Duration) -> Issue<()> {
    let debut = Instant::now();
    while !sain.exists() {
        if abime.exists() || debut.elapsed() >= limite {
            return Err("refus-support");
        }
        std::thread::sleep(Duration::from_millis(500));
    }
    Ok(())
}

/// Le système et ses données, et où les anciens attendent pendant une réinstallation.
const PAIRES: [(&str, &str); 2] = [("racine", "racine-avant"), ("var", "var-avant")];

/// Posé quand un système neuf est complet, retiré quand l'ancien est parti. Vide : les documents sont prouvés identiques.
const POSEE: &str = "abib-systeme-pose";
/// Le contenu de [`POSEE`] tant que les documents ne sont pas relus. L'ancien système ne part pas dans cet état.
const A_PROUVER: &str = "a prouver";
/// La copie de `/boot` d'avant, pour l'ancien système si la pose échoue.
const DEMARRAGE: &str = "demarrage-avant";

/// Celui dont la personne se sert. Une pose coupée a laissé l'ancien de côté ; une pose finie l'a remplacé.
fn vrai_systeme(lieu: &Path) -> Option<PathBuf> {
    let [(ici, la), _] = PAIRES;
    let (neuf, ancien) = (|| deploiement(&lieu.join(ici)), || deploiement(&lieu.join(la)));
    if lieu.join(POSEE).exists() { neuf().or_else(ancien) } else { ancien().or_else(neuf) }
}

/// `passwd`, `shadow` et `group`. Un fichier illisible, ou une personne sans mot de passe, est une erreur : jamais un
/// système sans comptes (C1).
fn identites(systeme: &Path) -> std::io::Result<[String; 3]> {
    let lire = |f: &str| read_to_string(systeme.join("etc").join(f));
    let lues = [lire("passwd")?, lire("shadow")?, lire("group")?];
    let [passwd, shadow, _] = &lues;
    let connue = |nom: &str| shadow.lines().any(|l| l.split(':').next() == Some(nom));
    if domaine::comptes(passwd).iter().any(|(nom, n)| domaine::personne(*n) && !connue(nom)) {
        return Err(std::io::Error::other("un compte n'a pas de ligne dans shadow"));
    }
    Ok(lues)
}

/// Quelqu'un a un compte sur ce système : il a servi.
fn a_servi(systeme: &Path) -> std::io::Result<bool> {
    let passwd = read_to_string(systeme.join("etc/passwd"))?;
    Ok(domaine::comptes(&passwd).iter().any(|(_, n)| domaine::personne(*n)))
}

/// Une réinstallation coupée après la pose : le neuf a pu servir depuis. Il reçoit les comptes qui lui manquent, et
/// l'ancien part. Mais si les documents n'ont jamais été prouvés et que personne n'a servi du neuf, l'ancien reste la
/// référence : la pose recommence.
fn finir_la_pose(lieu: &Path, comptes: &[String], jeter: &dyn Fn(&Path)) -> std::io::Result<()> {
    let marque = lieu.join(POSEE);
    let etat = match read_to_string(&marque) {
        Ok(etat) => etat,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(()),
        Err(e) => return Err(e),
    };
    let [(ici, la), _] = PAIRES;
    // Un système présent, mais que l'on ne sait pas lire, n'est pas un système absent : rien ne part (C1).
    let lire = |nom: &str| {
        let systeme = deploiement(&lieu.join(nom));
        if systeme.is_none() && lieu.join(nom).is_dir() {
            return Err(std::io::Error::other(format!("{nom} ne se lit pas")));
        }
        Ok(systeme)
    };
    if let Some(neuf) = lire(ici)? {
        if let Some(ancien) = lire(la)? {
            if etat == A_PROUVER && !a_servi(&neuf)? {
                return std::fs::remove_file(marque);
            }
            remettre(&neuf, comptes, &identites(&ancien)?)?;
        }
        return oublier(lieu, jeter);
    }
    std::fs::remove_file(marque)
}

/// Copie `/boot` dans le coffre avant qu'Anaconda la refasse. Une copie déjà là, avec l'ancien système de côté, vient
/// d'une réinstallation coupée : `/boot` a pu changer depuis, la copie reste la bonne.
fn garder_le_demarrage(lieu: &Path, boot: &Part) -> Issue<()> {
    let [(_, ancien), _] = PAIRES;
    let copie = lieu.join(DEMARRAGE);
    if copie.is_dir() && lieu.join(ancien).is_dir() {
        return Ok(());
    }
    let montage = Montage::nouveau(&dev(&boot.noyau).ok_or("rate")?, "boot", "ro,nosuid,nodev,noexec")
        .ok_or("rate-boot")?;
    copier_le_demarrage(&montage.0, &copie).map_err(ecriture)
}

/// Entière ou absente : le nom définitif vient en dernier.
fn copier_le_demarrage(boot: &Path, copie: &Path) -> std::io::Result<()> {
    let neuve = copie.with_extension("abib-neuf");
    for vieux in [neuve.as_path(), copie] {
        match std::fs::remove_dir_all(vieux) {
            Err(e) if e.kind() != std::io::ErrorKind::NotFound => return Err(e),
            _ => {}
        }
    }
    DirBuilder::new().mode(0o700).create(&neuve)?;
    let issue = recopier(boot, &neuve).and_then(|()| std::fs::rename(&neuve, copie));
    if issue.is_err() {
        // Disque plein : la place reprise ne reste pas prise.
        abib_etat::oter(&neuve);
    }
    issue
}

/// Tout le contenu d'un dossier, avec ses droits, ses liens et son contexte, puis sur le disque.
fn recopier(source: &Path, cible: &Path) -> std::io::Result<()> {
    let (Some(source), Some(cible)) = (source.join(".").to_str().map(str::to_owned), cible.to_str()) else {
        return Err(std::io::Error::other("chemin étrange"));
    };
    let rate = |_| std::io::Error::other("copie de /boot");
    faire(Command::new("/usr/bin/cp"), &["--archive", "--", &source, cible]).map_err(rate)?;
    faire(Command::new("/usr/bin/sync"), &["--file-system", cible]).map(drop).map_err(rate)
}

/// Le système revenu retrouve la partition qu'il attend : son contenu, et l'`UUID` que dit son `fstab`. Anaconda arrêté
/// avant de la refaire, elle est encore bonne : rien ne change. Sinon la copie sert, même gardée par un essai d'avant,
/// et sans copie l'écran dit que la machine peut ne plus démarrer.
fn rendre_le_demarrage(lieu: &Path, coffre: &Coffre) -> Issue<()> {
    let [(ici, _), _] = PAIRES;
    let racine = lieu.join(ici);
    let systeme = deploiement(&racine).ok_or("rate-retour")?;
    let fstab = read_to_string(systeme.join("etc/fstab")).unwrap_or_default();
    let uuid = demarrages(&fstab).next().ok_or("rate-retour")?;
    let part = dev(&coffre.boot.noyau).ok_or("rate")?;
    let bonne = || {
        let lu = faire(Command::new("/usr/sbin/blkid"), &["-p", "-s", "UUID", "-o", "value", &part]);
        lu.is_ok_and(|u| u.trim() == uuid)
            && Montage::nouveau(&part, "boot", "ro,nosuid,nodev,noexec")
                .is_some_and(|m| demarre(&systeme, &m.0, uuid))
    };
    if !bonne() {
        let copie = lieu.join(DEMARRAGE);
        if !demarrage::demarrable(&copie, Some(&racine)) {
            return Err("rate-retour");
        }
        let refaire = ["-F", "-q", "-L", "boot", "-U", uuid, &part];
        faire(Command::new("/usr/sbin/mkfs.ext4"), &refaire).map_err(deja_dit("rate-retour"))?;
        let montage = Montage::nouveau(&part, "boot", "rw,nosuid,nodev,noexec").ok_or("rate-retour")?;
        recopier(&copie, &montage.0).map_err(ecriture)?;
        montage.finir("rate-retour")?;
        if !bonne() {
            return Err("rate-retour");
        }
    }
    // Anaconda a pu écrire sur la partition EFI aussi : le menu y vise de nouveau l'ancienne partition.
    let esp = Montage::nouveau(&dev(&coffre.esp).ok_or("rate")?, "esp", "rw,nosuid,nodev,noexec")
        .ok_or("rate-esp")?;
    demarrage::esp(&systeme, &esp.0, uuid, &coffre.libre)?;
    esp.finir("rate-retour")?;
    // Elle prend la place de la personne, et le démarrage est revenu.
    abib_etat::oter(lieu.join(DEMARRAGE));
    Ok(())
}

fn ecriture(e: std::io::Error) -> &'static str {
    journal(&format!("sous-volumes : {e}"));
    "rate-ecriture"
}

fn fini(ancien: &str) -> String {
    format!("{ancien}-fini")
}

/// D'abord la note : coupé juste après, on saura encore quelle partition refaire.
fn noter_et_ecarter(lieu: &Path, boot: &Part, jeter: &dyn Fn(&Path)) -> std::io::Result<()> {
    demarrage::poser(&lieu.join(NOTEE), format!("{}\n{}\n", boot.partuuid, boot.uuid).as_bytes())?;
    ecarter(lieu, jeter)
}

/// Met l'ancien système de côté. Un ancien déjà de côté vient d'une réinstallation coupée : il reste, et c'est le
/// système à moitié posé qui part.
fn ecarter(lieu: &Path, jeter: &dyn Fn(&Path)) -> std::io::Result<()> {
    let [(_, racine), (_, var)] = PAIRES;
    // `racine` part toujours la première et revient la dernière. `var` seul de côté reste d'un effacement coupé.
    if !lieu.join(racine).is_dir() && lieu.join(var).is_dir() {
        std::fs::rename(lieu.join(var), lieu.join(fini(var)))?;
    }
    for (ici, la) in PAIRES {
        jeter(&lieu.join(fini(la)));
        if lieu.join(la).is_dir() {
            jeter(&lieu.join(ici));
        } else {
            std::fs::rename(lieu.join(ici), lieu.join(la))?;
        }
    }
    Ok(())
}

fn revenir(lieu: &Path, jeter: &dyn Fn(&Path)) -> std::io::Result<()> {
    // Le neuf part : l'identité qu'il a donnée à `/boot` ne doit pas partir avec lui. Disque plein, la note attend la
    // place que le neuf va rendre : elle n'empêche jamais l'ancien de revenir.
    let mut reste = None;
    if let (Some(neuf), Ok(note)) = (deploiement(&lieu.join(PAIRES[0].0)), read_to_string(lieu.join(NOTEE))) {
        let fstab = read_to_string(neuf.join("etc/fstab")).unwrap_or_default();
        let note = demarrages(&fstab).fold(note, |n, u| n + u + "\n");
        if demarrage::poser(&lieu.join(NOTEE), note.as_bytes()).is_err() {
            reste = Some(note);
        }
    }
    for (ici, la) in PAIRES.into_iter().rev() {
        jeter(&lieu.join(ici));
        std::fs::rename(lieu.join(la), lieu.join(ici))?;
    }
    reste.map_or(Ok(()), |note| demarrage::poser(&lieu.join(NOTEE), note.as_bytes()))
}

/// Tous changent de nom d'abord : coupé pendant l'effacement, l'ancien ne passe pas pour un système à reprendre.
fn oublier(lieu: &Path, jeter: &dyn Fn(&Path)) -> std::io::Result<()> {
    for (_, ancien) in PAIRES.into_iter().filter(|(_, a)| lieu.join(a).is_dir()) {
        jeter(&lieu.join(fini(ancien)));
        std::fs::rename(lieu.join(ancien), lieu.join(fini(ancien)))?;
    }
    for (_, ancien) in PAIRES {
        jeter(&lieu.join(fini(ancien)));
    }
    match std::fs::remove_dir_all(lieu.join(DEMARRAGE)) {
        Err(e) if e.kind() != std::io::ErrorKind::NotFound => return Err(e),
        _ => {}
    }
    for marque in [NOTEE, POSEE] {
        match std::fs::remove_file(lieu.join(marque)) {
            Err(e) if e.kind() != std::io::ErrorKind::NotFound => return Err(e),
            _ => {}
        }
    }
    Ok(())
}

fn jeter(sous_volume: &Path) {
    if let Some(chemin) = sous_volume.to_str().filter(|_| sous_volume.is_dir()) {
        tenter(Command::new("/usr/sbin/btrfs"), &["subvolume", "delete", "--recursive", chemin]);
    }
}

/// Les comptes reviennent avec leur numéro et leur mot de passe : chacun retrouve ses fichiers, et eux seuls.
fn remettre(
    systeme: &Path,
    comptes: &[String],
    [passwd, shadow, group]: &[String; 3],
) -> std::io::Result<()> {
    let etc = systeme.join("etc");
    for (nom, ancien) in [("passwd", passwd), ("shadow", shadow)] {
        let chemin = etc.join(nom);
        let ici = read_to_string(&chemin)?;
        // Le même fichier, pas un nouveau : ses droits et son contexte SELinux restent.
        std::fs::write(&chemin, format!("{ici}{}", garder::personnes(ancien, &ici, comptes)))?;
    }
    let chemin = etc.join("group");
    let ici = read_to_string(&chemin)?;
    let ici = format!("{ici}{}", garder::personnes(group, &ici, comptes));
    std::fs::write(&chemin, garder::groupes(group, &ici, comptes))?;
    for nom in ["passwd", "shadow", "group", "."] {
        File::open(etc.join(nom))?.sync_all()?;
    }
    // Relus sur place : l'ancien système ne part qu'avec des comptes vraiment revenus.
    let [passwd_ici, shadow_ici, _] = identites(systeme)?;
    let manque =
        garder::personnes(passwd, &passwd_ici, comptes) + &garder::personnes(shadow, &shadow_ici, comptes);
    if manque.is_empty() { Ok(()) } else { Err(std::io::Error::other("un compte n'est pas revenu")) }
}

impl Drop for Secours {
    fn drop(&mut self) {
        self.fermer();
    }
}

pub(crate) fn repondre() {
    if let Err(e) = DirBuilder::new().recursive(true).mode(0o700).create(LIEU) {
        return journal(&format!("{LIEU} : {e}"));
    }
    let mut secours = Secours::default();
    // Ceux du disque ouvert, et d'aucun autre.
    let mut constats = None;
    let mut entree = BufReader::new(std::io::stdin());
    loop {
        let mut ligne = String::new();
        // Une demande tient en 64 Kio. La connexion fermée, tout se démonte.
        match entree.by_ref().take(65_536).read_line(&mut ligne) {
            Ok(n) if n > 0 => {}
            _ => return,
        }
        let Ok(demande) = serde_json::from_str::<Demande>(&ligne) else {
            dire(&Reponse::Erreur("rate".into()));
            continue;
        };
        journal(&format!("demande : {demande:?}"));
        let fait = |i: Issue<()>| i.map(|()| Reponse::Fait);
        let issue = match demande {
            Demande::Regarder => Secours::regarder().map(Reponse::Vue),
            Demande::Ouvrir { volume, secret } => {
                constats = None;
                secours.ouvrir(&volume, &secret).map(Reponse::Ouvert)
            }
            Demande::Verifier => secours.verifier().map(|c| {
                constats = Some(c.clone());
                Reponse::Constats(c)
            }),
            Demande::Copier { comptes, vers } => secours.copier(&comptes, &vers),
            Demande::Precedente => fait(secours.precedente()),
            Demande::Reparer => fait(secours.reparer()),
            Demande::Reinstaller { secret, langue, clavier } => {
                fait(secours.reinstaller(&secret, &langue, &clavier))
            }
            Demande::Effacer { secret, recopie } => fait(secours.effacer(&secret, &recopie)),
            Demande::Rapport { vers } => fait(secours.rapport(&vers, constats.as_deref())),
            // Un terminal d'administration, sur l'écran texte : seulement après la phrase du disque (SEC-008).
            Demande::Terminal => fait(secours.malade().and_then(|_| {
                let ordre = ["start", "--no-block", "abib-secours-terminal.service"];
                faire(Command::new("/usr/bin/systemctl"), &ordre).map(drop).map_err(deja_dit("rate"))
            })),
            Demande::Redemarrer => {
                secours.fermer();
                fait(
                    faire(Command::new("/usr/bin/systemctl"), &["reboot"])
                        .map(drop)
                        .map_err(deja_dit("rate")),
                )
            }
        };
        if !dire(&issue.unwrap_or_else(|cle| Reponse::Erreur(cle.into()))) {
            return;
        }
    }
}

#[cfg(test)]
mod essais {
    use super::*;

    #[test]
    fn sec_002_la_fouille_ne_sort_que_les_comptes_choisis() {
        let deux = fouille(&["awa".into(), "jean.p".into()]).unwrap();
        assert_eq!(deux, "^/(|home(|/(awa|jean[.]p)(|/.*)))$");
        assert_eq!(fouille(&[]).unwrap(), "^/(|home(|/.*))$");
        assert_eq!(fouille(&["a|b".into()]), Err("rate"));
    }

    #[test]
    fn la_cible_se_demonte_du_dernier_montage_au_premier() {
        let table = "30 1 0:2 / / rw shared:1 - overlay o rw\n\
                     90 30 0:5 / /mnt/sysimage rw shared:2 - btrfs d rw\n\
                     91 90 0:5 /var /mnt/sysimage/var rw shared:3 - btrfs d rw\n\
                     92 30 0:5 / /mnt/sysroot rw shared:2 - btrfs d rw\n\
                     93 30 8:1 / /mnt/sysroot-autre rw - ext4 e rw\n";
        assert_eq!(montes(table), ["/mnt/sysroot", "/mnt/sysimage/var", "/mnt/sysimage"]);
        assert!(montes("").is_empty());
    }

    /// C1, INS-009 : à côté d'un autre Linux chiffré, sa partition `boot` n'est jamais prise pour la nôtre.
    #[test]
    fn ins_009_le_demarrage_d_un_voisin_n_est_jamais_le_notre() {
        let part = |n: u32, format: &str, uuid: &str, etiquette: &str, debut: u64, taille: u64| Part {
            noyau: format!("vda{n}"),
            numero: n,
            genre: if n == 1 { ESP.into() } else { String::new() },
            partuuid: format!("p-{n}"),
            format: format.into(),
            uuid: uuid.into(),
            etiquette: etiquette.into(),
            debut: debut * MIO,
            taille: taille * MIO,
        };
        let mut disque = vec![
            part(1, "vfat", "E", "", 1, 1024),
            part(2, "ext4", "voisin", "boot", 1025, 2048),
            part(3, "crypto_LUKS", "L1", "", 3073, 8192),
            part(4, "ext4", "nous", "boot", 11_265, 2048),
            part(5, "crypto_LUKS", "L2", "", 13_313, 40_000),
        ];
        let fstab = "# fstab\nUUID=x / btrfs subvol=racine 0 0\nUUID=nous /boot ext4 defaults 1 2\n";
        let trouve = |d: &[Part], c: &str, f: &str, n: &str| boot_de(d, c, f, n).map(|p| p.noyau.clone());
        assert_eq!(trouve(&disque, "vda5", fstab, "").as_deref(), Some("vda4"));
        // Coupée pendant le formatage : plus d'identité, ou une neuve. La note, dans le coffre, la retrouve.
        for (format, uuid, nom) in [("", "", ""), ("ext4", "neuve", kickstart::REFAITE)] {
            disque[3] = part(4, format, uuid, nom, 11_265, 2048);
            assert_eq!(trouve(&disque, "vda5", fstab, "p-4\n").as_deref(), Some("vda4"), "{format} {uuid}");
            // Sans note, à côté d'un voisin, même collée au coffre : ce pourrait être la sienne.
            assert_eq!(trouve(&disque, "vda5", fstab, ""), None);
            assert_eq!(trouve(&disque, "vda5", "", "p-9"), None);
        }
        // Un autre système l'a prise et formatée depuis : la note ne vaut plus.
        for nom in ["", "boot"] {
            disque[3] = part(4, "ext4", "fedora", nom, 11_265, 2048);
            assert_eq!(trouve(&disque, "vda5", fstab, "p-4"), None, "{nom}");
        }
        // Seule avec notre coffre, elle est forcément la nôtre.
        let seuls = [disque[0].clone(), disque[3].clone(), disque[4].clone()];
        assert_eq!(trouve(&seuls, "vda5", fstab, "").as_deref(), Some("vda4"));
        let loin = [disque[0].clone(), disque[1].clone(), disque[4].clone()];
        assert_eq!(trouve(&loin, "vda5", fstab, ""), None);
    }

    /// SEC-003 : un menu fait pour un système disparu ne passe pas pour bon, même avec le même noyau.
    #[test]
    fn sec_003_le_menu_doit_lancer_ce_systeme_ci() {
        let lieu = std::env::temp_dir().join(format!("abib-menu-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&lieu);
        let (racine, boot) = (lieu.join("racine"), lieu.join("boot"));
        let systeme = racine.join("ostree/deploy/default/deploy/a.0");
        for d in [systeme.join("etc"), boot.join("loader/entries"), boot.join("grub2"), boot.join("ostree/a")]
        {
            std::fs::create_dir_all(d).unwrap();
        }
        std::fs::write(systeme.join("etc/fstab"), "UUID=u-4 /boot ext4 defaults 1 2\n").unwrap();
        std::fs::write(boot.join("grub2/grub.cfg"), "").unwrap();
        std::fs::write(boot.join("ostree/a/vmlinuz"), "").unwrap();
        let menu =
            "title ABIB 1\nversion 1\nlinux /ostree/a/vmlinuz\noptions ostree=/ostree/boot.1/default/a/0\n";
        std::fs::write(boot.join("loader/entries/ostree-1.conf"), menu).unwrap();
        assert!(!demarre(&systeme, &boot, "u-4"), "le menu lance un système absent");
        std::fs::create_dir_all(racine.join("ostree/boot.1/default/a/0")).unwrap();
        assert!(demarre(&systeme, &boot, "u-4"));
        assert!(!demarre(&systeme, &boot, "refaite"), "le système attend une autre partition");
        std::fs::remove_dir_all(&lieu).unwrap();
    }

    /// `/boot` a repris son vrai nom, et la pose n'est pas encore marquée finie : le neuf seul connaît son identité.
    #[test]
    fn sec_s4_coupee_a_la_toute_fin_la_partition_se_retrouve_encore() {
        let lieu = std::env::temp_dir().join(format!("abib-note-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&lieu);
        let jeter = |p: &Path| {
            let _ = std::fs::remove_dir_all(p);
        };
        let systeme = |nom: &str, uuid: &str| {
            let etc = lieu.join(nom).join("ostree/deploy/default/deploy/a.0/etc");
            std::fs::create_dir_all(&etc).unwrap();
            std::fs::write(etc.join("passwd"), "").unwrap();
            std::fs::write(etc.join("fstab"), format!("UUID={uuid} /boot ext4 defaults 1 2\n")).unwrap();
        };
        let disque = |uuid: &str| {
            let json = format!(
                r#"{{"blockdevices":[{{"children":[
                {{"name":"vda2","partuuid":"p-2","fstype":"ext4","uuid":"voisin","label":"boot"}},
                {{"name":"vda3","partuuid":"p-3","fstype":"crypto_LUKS","uuid":"L"}},
                {{"name":"vda4","partuuid":"p-4","fstype":"ext4","uuid":"{uuid}","label":"boot"}},
                {{"name":"vda5","partuuid":"p-5","fstype":"crypto_LUKS","uuid":"N"}}]}}]}}"#
            );
            parts(&json).unwrap()
        };
        let quatre = |uuid: &str| disque(uuid).remove(2);
        let trouve = |uuid: &str| {
            let note = read_to_string(lieu.join(NOTEE)).unwrap_or_default();
            boot_de(&disque(uuid), "vda5", &fstabs(&lieu), &note).map(|p| p.noyau.clone())
        };
        systeme("racine", "vieille");
        std::fs::create_dir_all(lieu.join("var")).unwrap();
        noter_et_ecarter(&lieu, &quatre("vieille"), &jeter).unwrap();
        // La pose finie, le courant part avant la marque.
        systeme("racine", "neuve");
        std::fs::create_dir_all(lieu.join("var")).unwrap();
        assert_eq!(trouve("neuve").as_deref(), Some("vda4"));
        // On recommence, et le courant part avant le formatage.
        noter_et_ecarter(&lieu, &quatre("neuve"), &jeter).unwrap();
        assert_eq!(trouve("neuve").as_deref(), Some("vda4"));
        assert_eq!(trouve("fedora"), None, "un autre système l'a prise");
        // Anaconda se plaint après avoir tout fini : l'ancien revient, la partition reste connue.
        systeme("racine", "troisieme");
        std::fs::create_dir_all(lieu.join("var")).unwrap();
        revenir(&lieu, &jeter).unwrap();
        assert_eq!(trouve("troisieme").as_deref(), Some("vda4"));
        // La note refuse de s'écrire : l'ancien revient quand même.
        noter_et_ecarter(&lieu, &quatre("troisieme"), &jeter).unwrap();
        systeme("racine", "quatrieme");
        std::fs::create_dir_all(lieu.join("var")).unwrap();
        std::fs::create_dir_all(lieu.join(NOTEE).with_extension("abib-neuf")).unwrap();
        assert!(revenir(&lieu, &jeter).is_err());
        assert!(lieu.join("racine").is_dir() && !lieu.join("racine-avant").exists());
        assert_eq!(trouve("quatrieme"), None);
        // Disque plein, puis le neuf rend sa place : la note s'écrit alors.
        noter_et_ecarter(&lieu, &quatre("troisieme"), &|_| {}).unwrap_err();
        let obstacle = lieu.join(NOTEE).with_extension("abib-neuf");
        std::fs::remove_dir_all(&obstacle).unwrap();
        noter_et_ecarter(&lieu, &quatre("troisieme"), &jeter).unwrap();
        systeme("racine", "cinquieme");
        std::fs::create_dir_all(lieu.join("var")).unwrap();
        std::fs::create_dir_all(&obstacle).unwrap();
        let rendre = |p: &Path| {
            jeter(p);
            jeter(&obstacle);
        };
        revenir(&lieu, &rendre).unwrap();
        assert_eq!(trouve("cinquieme").as_deref(), Some("vda4"));
        std::fs::remove_dir_all(&lieu).unwrap();
    }

    #[test]
    fn les_partitions_se_lisent() {
        let json = r#"{"blockdevices":[{"name":"vda","partn":null,"parttype":null,"partuuid":null,"fstype":null,"uuid":null,"label":null,"children":[
          {"name":"vda1","partn":1,"parttype":"c12a7328-f81f-11d2-ba4b-00a0c93ec93b","partuuid":"a-1","fstype":"vfat","uuid":"AB","label":null},
          {"name":"vda2","partn":2,"parttype":"x","partuuid":"a-2","fstype":"ext4","uuid":"u-2","label":"boot","start":2099200,"size":2147483648}]}]}"#;
        let lues = parts(json).unwrap();
        assert_eq!((lues[0].numero, lues[0].genre.as_str()), (1, ESP));
        assert_eq!(lues[1].etiquette, "boot");
        assert_eq!((lues[1].debut, lues[1].taille), (1025 * MIO, TAILLE_BOOT));
    }

    #[test]
    fn sec_005_rien_ne_se_fait_sans_avoir_ouvert_le_disque() {
        let mut s = Secours::default();
        assert_eq!(s.verifier().err(), Some("rate-ferme"));
        assert_eq!(s.effacer("phrase", "nom").err(), Some("rate-ferme"));
        assert_eq!(s.reparer().err(), Some("rate-ferme"));
        assert_eq!(s.precedente().err(), Some("rate-ferme"));
        assert_eq!(s.copier(&[], "sdb1").err(), Some("rate-ferme"));
    }

    #[test]
    fn sec_s4_une_reinstallation_coupee_recommence_sans_perdre_l_ancien_systeme() {
        let lieu = std::env::temp_dir().join(format!("abib-ecarter-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&lieu);
        let jeter = |p: &Path| {
            let _ = std::fs::remove_dir_all(p);
        };
        let poser = |nom: &str, quoi: &str| {
            std::fs::create_dir_all(lieu.join(nom)).unwrap();
            std::fs::write(lieu.join(nom).join("quoi"), quoi).unwrap();
        };
        let lu = |nom: &str| read_to_string(lieu.join(nom).join("quoi")).unwrap_or_default();
        for nom in ["racine", "var", "home"] {
            poser(nom, "ancien");
        }
        let json = r#"{"blockdevices":[{"children":[{"name":"vda4","partuuid":"p-4","uuid":"u-4"}]}]}"#;
        let boot = parts(json).unwrap().remove(0);
        // La note est écrite avant tout le reste, même si la suite échoue.
        assert!(noter_et_ecarter(&lieu.join("var"), &boot, &jeter).is_err());
        assert_eq!(read_to_string(lieu.join("var").join(NOTEE)).unwrap(), "p-4\nu-4\n");
        std::fs::write(lieu.join(NOTEE), "p-4").unwrap();
        // Coupée entre les deux changements de nom.
        std::fs::rename(lieu.join("racine"), lieu.join("racine-avant")).unwrap();
        ecarter(&lieu, &jeter).unwrap();
        assert_eq!((lu("racine-avant"), lu("var-avant")), ("ancien".into(), "ancien".into()));
        // Coupée pendant la copie : la moitié posée part, l'ancien reste.
        poser("racine", "moitié");
        poser("var", "moitié");
        ecarter(&lieu, &jeter).unwrap();
        assert!(!lieu.join("racine").exists() && !lieu.join("var").exists());
        assert_eq!((lu("racine-avant"), lu("var-avant")), ("ancien".into(), "ancien".into()));
        // Ratée : l'ancien revient.
        poser("racine", "moitié");
        revenir(&lieu, &jeter).unwrap();
        assert_eq!((lu("racine"), lu("var")), ("ancien".into(), "ancien".into()));
        // Réussie, avec un reste d'effacement coupé.
        poser("racine-avant-fini", "reste");
        ecarter(&lieu, &jeter).unwrap();
        poser("racine", "neuf");
        poser("var", "neuf");
        oublier(&lieu, &jeter).unwrap();
        let mut noms: Vec<_> = read_dir(&lieu).unwrap().map(|e| e.unwrap().file_name()).collect();
        noms.sort();
        assert_eq!(
            (noms, lu("racine"), lu("home")),
            (vec!["home".into(), "racine".into(), "var".into()], "neuf".into(), "ancien".into())
        );
        std::fs::remove_dir_all(&lieu).unwrap();
    }

    /// C1 : coupée après une pose réussie, la réinstallation ne fait plus jamais revenir le système d'avant.
    #[test]
    fn sec_s4_un_systeme_pose_puis_utilise_n_est_jamais_remplace_par_le_vieux() {
        let lieu = std::env::temp_dir().join(format!("abib-pose-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&lieu);
        let jeter = |p: &Path| {
            let _ = std::fs::remove_dir_all(p);
        };
        let poser = |nom: &str, comptes: &str| {
            let etc = lieu.join(nom).join("ostree/deploy/default/deploy/a.0/etc");
            std::fs::create_dir_all(&etc).unwrap();
            for f in ["passwd", "shadow"] {
                std::fs::write(etc.join(f), comptes).unwrap();
            }
            std::fs::write(etc.join("group"), "wheel:x:10:\n").unwrap();
        };
        let dossier = |nom: &str, quoi: &str| {
            std::fs::create_dir_all(lieu.join(nom)).unwrap();
            std::fs::write(lieu.join(nom).join("quoi"), quoi).unwrap();
        };
        let var = |nom: &str| read_to_string(lieu.join(nom).join("quoi")).unwrap_or_default();
        let comptes = ["awa".to_owned(), "moussa".to_owned()];

        // Coupée après la pose, avant l'effacement. La machine a servi, avec un compte neuf.
        poser("racine-avant", "root:x:0:\nawa:x:1000:\n");
        dossier("var-avant", "vieux");
        poser("racine", "root:x:0:\nmoussa:x:1001:\n");
        dossier("var", "actuel");
        std::fs::write(lieu.join(POSEE), "").unwrap();
        assert!(vrai_systeme(&lieu).unwrap().starts_with(lieu.join("racine")));
        finir_la_pose(&lieu, &comptes, &jeter).unwrap();
        let [passwd, ..] = identites(&vrai_systeme(&lieu).unwrap()).unwrap();
        assert_eq!(passwd, "root:x:0:\nmoussa:x:1001:\nawa:x:1000:\n");
        assert!(!lieu.join("racine-avant").exists() && !lieu.join("var-avant").exists());
        assert!(!lieu.join(POSEE).exists() && var("var") == "actuel");

        // Coupée entre les deux changements de nom de l'effacement, sans marque.
        dossier("var-avant", "vieux");
        ecarter(&lieu, &jeter).unwrap();
        assert_eq!(var("var-avant"), "actuel");
        // Anaconda échoue : le système d'avant est bien l'actuel. Le retour coupé au milieu se reprend aussi.
        std::fs::rename(lieu.join("var-avant"), lieu.join("var")).unwrap();
        ecarter(&lieu, &jeter).unwrap();
        revenir(&lieu, &jeter).unwrap();
        assert_eq!(var("var"), "actuel");
        assert!(vrai_systeme(&lieu).unwrap().starts_with(lieu.join("racine")));
        std::fs::remove_dir_all(&lieu).unwrap();
    }

    /// C1 : les documents ne sont pas prouvés, ou un compte ne se lit pas. L'ancien système reste disponible.
    #[test]
    fn sec_004_l_ancien_systeme_ne_part_que_sur_des_preuves() {
        let lieu = std::env::temp_dir().join(format!("abib-preuves-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&lieu);
        let jeter = |p: &Path| {
            let _ = std::fs::remove_dir_all(p);
        };
        let etc = |nom: &str| lieu.join(nom).join("ostree/deploy/default/deploy/a.0/etc");
        let poser = |nom: &str, comptes: &str| {
            std::fs::create_dir_all(etc(nom)).unwrap();
            for f in ["passwd", "shadow", "group"] {
                std::fs::write(etc(nom).join(f), comptes).unwrap();
            }
        };
        let comptes = ["awa".to_owned()];
        poser("racine-avant", "root:x:0:\nawa:x:1000:\n");
        poser("racine", "root:x:0:\n");
        std::fs::create_dir_all(lieu.join("var-avant")).unwrap();

        // Les documents ont changé pendant la pose : au nouvel essai, l'ancien est toujours là, et c'est lui le vrai.
        std::fs::write(lieu.join(POSEE), A_PROUVER).unwrap();
        finir_la_pose(&lieu, &comptes, &jeter).unwrap();
        assert!(vrai_systeme(&lieu).unwrap().starts_with(lieu.join("racine-avant")));
        assert!(lieu.join("var-avant").is_dir() && !lieu.join(POSEE).exists());

        // `shadow` ne se lit plus : ni compte sans mot de passe, ni ancien système supprimé.
        std::fs::write(lieu.join(POSEE), "").unwrap();
        for casse in ["absent", "vide"] {
            match casse {
                "absent" => std::fs::remove_file(etc("racine-avant").join("shadow")).unwrap(),
                _ => std::fs::write(etc("racine-avant").join("shadow"), "").unwrap(),
            }
            assert!(identites(&etc("racine-avant").join("..")).is_err(), "{casse}");
            assert!(finir_la_pose(&lieu, &comptes, &jeter).is_err(), "{casse}");
            assert!(etc("racine-avant").is_dir() && lieu.join(POSEE).exists());
            assert_eq!(read_to_string(etc("racine").join("passwd")).unwrap(), "root:x:0:\n");
        }
        // L'ancien est là, et son `passwd` ne se lit plus : ce n'est pas un ancien système absent.
        std::fs::remove_file(etc("racine-avant").join("passwd")).unwrap();
        for etat in [A_PROUVER, ""] {
            std::fs::write(lieu.join(POSEE), etat).unwrap();
            assert!(finir_la_pose(&lieu, &comptes, &jeter).is_err(), "{etat}");
            assert!(etc("racine-avant").is_dir() && lieu.join(POSEE).exists());
        }
        std::fs::remove_dir_all(&lieu).unwrap();
    }

    /// C1 : la copie de `/boot` est entière ou absente, et une réinstallation reprise ne l'écrase pas.
    #[test]
    fn sec_004_le_demarrage_d_avant_se_garde_en_entier() {
        let lieu = std::env::temp_dir().join(format!("abib-boot-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&lieu);
        let (boot, copie) = (lieu.join("boot"), lieu.join(DEMARRAGE));
        std::fs::create_dir_all(boot.join("loader.1/entries")).unwrap();
        std::fs::write(boot.join("loader.1/entries/a.conf"), "title ABIB 1\n").unwrap();
        std::os::unix::fs::symlink("loader.1", boot.join("loader")).unwrap();
        // Le reste d'une copie coupée ne compte pas.
        std::fs::create_dir_all(copie.with_extension("abib-neuf").join("moitie")).unwrap();
        copier_le_demarrage(&boot, &copie).unwrap();
        assert_eq!(read_to_string(copie.join("loader/entries/a.conf")).unwrap(), "title ABIB 1\n");
        assert!(copie.join("loader").is_symlink() && !copie.join("moitie").exists());
        assert!(copier_le_demarrage(&lieu.join("absent"), &copie).is_err());
        assert!(!copie.exists(), "une copie ratée ne passe pas pour bonne");
        assert!(!copie.with_extension("abib-neuf").exists(), "elle ne garde pas la place");

        let json = r#"{"blockdevices":[{"children":[{"name":"absent0","partuuid":"p","uuid":"u"}]}]}"#;
        let part = parts(json).unwrap().remove(0);
        std::fs::create_dir_all(&copie).unwrap();
        std::fs::create_dir_all(lieu.join("racine-avant")).unwrap();
        assert_eq!(garder_le_demarrage(&lieu, &part), Ok(()), "déjà gardé avant la coupure");
        std::fs::remove_dir_all(&lieu).unwrap();
    }

    #[test]
    fn sec_004_la_reinstallation_attend_la_relecture_de_la_cle() {
        let lieu = std::env::temp_dir().join(format!("abib-support-{}", std::process::id()));
        std::fs::create_dir_all(&lieu).unwrap();
        let (sain, abime) = (lieu.join("sain"), lieu.join("abime"));
        assert_eq!(attendre_support(&sain, &abime, Duration::ZERO), Err("refus-support"));
        let marque = sain.clone();
        let relecture = std::thread::spawn(move || {
            std::thread::sleep(Duration::from_millis(100));
            std::fs::write(marque, "").unwrap();
        });
        assert_eq!(attendre_support(&sain, &abime, RELECTURE), Ok(()));
        relecture.join().unwrap();
        std::fs::remove_file(&sain).unwrap();
        std::fs::write(&abime, "").unwrap();
        assert_eq!(attendre_support(&sain, &abime, RELECTURE), Err("refus-support"));
        std::fs::remove_dir_all(&lieu).unwrap();
    }

    #[test]
    fn un_nom_de_disque_ne_devient_jamais_un_ordre() {
        for faux in ["", "../etc", "sda;reboot", "-rf", "sda b", ".x"] {
            assert_eq!(dev(faux), None, "{faux}");
        }
        assert_eq!(dev("nvme0n1p3").as_deref(), Some("/dev/nvme0n1p3"));
    }
}

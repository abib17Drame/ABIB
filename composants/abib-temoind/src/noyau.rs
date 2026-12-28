// SPDX-License-Identifier: GPL-3.0-or-later
//! Le programme noyau : chargé une fois, épinglé, il tient sans ce service (TEM-011).
use std::error::Error;
use std::fs::File;
use std::net::{IpAddr, Ipv6Addr};
use std::path::Path;

use aya::maps::{Array, HashMap, Map, MapData, RingBuf};
use aya::programs::links::FdLink;
use aya::programs::{CgroupAttachMode, CgroupSkb, CgroupSkbAttachType};
use aya::{EbpfLoader, include_bytes_aligned};

const TOUJOURS: u64 = u64::MAX;
/// Ce qu'un compte envoie hors de toute unité. Le même nombre que dans noyau.c.
const HORS_UNITE: u64 = 1 << 62;
const SENS: [(&str, CgroupSkbAttachType); 2] =
    [("sortie", CgroupSkbAttachType::Egress), ("entree", CgroupSkbAttachType::Ingress)];

pub(crate) type Resultat<T> = Result<T, Box<dyn Error + Send + Sync>>;
type Table<C, V> = HashMap<MapData, C, V>;
/// Application, puis adresse sur seize octets.
type Destination = [u64; 3];

#[allow(missing_debug_implementations, reason = "les tables d'aya n'en ont pas")]
pub(crate) struct Noyau {
    envois: Table<u64, u64>,
    destinations: Table<Destination, u64>,
    coupures: Table<u64, u64>,
    connus: Table<u64, u64>,
    regles: Array<MapData, [u64; 3]>,
}

#[allow(missing_debug_implementations, reason = "l'anneau d'aya n'en a pas")]
pub(crate) struct Appels(pub(crate) RingBuf<MapData>);

/// Le compte d'un envoi hors unité.
pub(crate) fn hors_unite(id: u64) -> Option<u32> {
    id.checked_sub(HORS_UNITE).and_then(|compte| u32::try_from(compte).ok())
}

impl Appels {
    /// Les identifiants à reconnaître. Vide l'anneau.
    pub(crate) fn lire(&mut self) -> Vec<u64> {
        let mut ids = Vec::new();
        while let Some(appel) = self.0.next() {
            ids.extend(appel.first_chunk::<8>().map(|o| u64::from_ne_bytes(*o)));
        }
        ids
    }
}

/// Le temps du noyau, veille comprise.
fn maintenant() -> u64 {
    let t = rustix::time::clock_gettime(rustix::time::ClockId::Boottime);
    let secondes = u64::try_from(t.tv_sec).unwrap_or(0);
    secondes.saturating_mul(1_000_000_000).saturating_add(u64::try_from(t.tv_nsec).unwrap_or(0))
}

/// `reste` en secondes. Absent : jusqu'à nouvel ordre.
fn echeance(reste: Option<i64>) -> u64 {
    let Some(reste) = reste else { return TOUJOURS };
    maintenant().saturating_add(u64::try_from(reste).unwrap_or(0).saturating_mul(1_000_000_000))
}

impl Noyau {
    /// `preparer` remplit les tables avant que le premier paquet ne soit jugé.
    pub(crate) fn poser(
        cgroup: &Path,
        epingles: &Path,
        profondeur: u32,
        preparer: impl FnOnce(&mut Self) -> Resultat<()>,
    ) -> Resultat<(Self, Appels)> {
        let complet = SENS.iter().all(|(nom, _)| epingles.join(nom).exists());
        if !complet && epingles.exists() {
            // Un arrêt en pleine pose laisse des tables sans programme : on repart de l'état gardé sur disque.
            std::fs::remove_dir_all(epingles)?;
        }
        std::fs::create_dir_all(epingles)?;
        if complet {
            let ouvrir = |nom: &str| MapData::from_pin(epingles.join(nom));
            let mut noyau = Self {
                envois: Map::LruHashMap(ouvrir("envois")?).try_into()?,
                destinations: Map::LruHashMap(ouvrir("destinations")?).try_into()?,
                coupures: Map::HashMap(ouvrir("coupures")?).try_into()?,
                connus: Map::LruHashMap(ouvrir("connus")?).try_into()?,
                regles: Map::Array(ouvrir("regles")?).try_into()?,
            };
            preparer(&mut noyau)?;
            return Ok((noyau, Appels(Map::RingBuf(ouvrir("appels")?).try_into()?)));
        }
        let mut charge = EbpfLoader::new()
            .default_map_pin_directory(epingles)
            .override_global("PROFONDEUR", &profondeur, true)
            .load(include_bytes_aligned!(concat!(env!("OUT_DIR"), "/noyau.o")))?;
        let mut prendre = |nom: &str| charge.take_map(nom).ok_or_else(|| format!("table absente : {nom}"));
        let mut noyau = Self {
            envois: prendre("envois")?.try_into()?,
            destinations: prendre("destinations")?.try_into()?,
            coupures: prendre("coupures")?.try_into()?,
            connus: prendre("connus")?.try_into()?,
            regles: prendre("regles")?.try_into()?,
        };
        let appels = Appels(prendre("appels")?.try_into()?);
        preparer(&mut noyau)?;
        let dossier = File::open(cgroup)?;
        for (nom, sens) in SENS {
            let programme: &mut CgroupSkb = charge.program_mut(nom).ok_or("programme absent")?.try_into()?;
            programme.load()?;
            let lien = programme.attach(&dossier, sens, CgroupAttachMode::Single)?;
            let lien: FdLink = programme.take_link(lien)?.try_into()?;
            lien.pin(epingles.join(nom))?;
        }
        Ok((noyau, appels))
    }

    /// Le total de chaque application depuis le démarrage.
    pub(crate) fn envois(&self) -> Vec<(u64, u64)> {
        self.envois.iter().flatten().collect()
    }

    pub(crate) fn destinations(&self) -> Vec<((u64, IpAddr), u64)> {
        let ligne = |([id, haut, bas], n): (Destination, u64)| {
            let mut octets = [0; 16];
            let (a, b) = octets.split_at_mut(8);
            a.copy_from_slice(&haut.to_ne_bytes());
            b.copy_from_slice(&bas.to_ne_bytes());
            ((id, IpAddr::V6(Ipv6Addr::from(octets)).to_canonical()), n)
        };
        self.destinations.iter().flatten().map(ligne).collect()
    }

    /// L'application est reconnue : coupée ou non, elle n'attend plus.
    pub(crate) fn connaitre(&mut self, id: u64) -> Resultat<()> {
        Ok(self.connus.insert(&id, &1, 0)?)
    }

    pub(crate) fn couper(&mut self, id: u64, reste: Option<i64>) -> Resultat<()> {
        Ok(self.coupures.insert(&id, &echeance(reste), 0)?)
    }

    pub(crate) fn rendre(&mut self, id: u64) {
        #[expect(clippy::let_underscore_must_use, reason = "absente : elle n'était pas coupée")]
        let _ = self.coupures.remove(&id);
    }

    /// Elle attend de nouveau, tant qu'une coupure tient (TEM-011).
    pub(crate) fn oublier(&mut self, id: u64) {
        #[expect(clippy::let_underscore_must_use, reason = "absente : elle attend déjà")]
        let _ = self.connus.remove(&id);
    }

    /// `prudence` : il reste une coupure, pour ce temps. `tout` : plus rien ne sort.
    pub(crate) fn regler(&mut self, prudence: Option<Option<i64>>, tout: bool) -> Resultat<()> {
        Ok(self.regles.set(0, &[prudence.map_or(0, echeance), u64::from(tout), 0], 0)?)
    }
}

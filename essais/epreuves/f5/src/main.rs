// SPDX-License-Identifier: GPL-3.0-or-later
//! Épreuve F5 : le Témoin réduit à l'essentiel.
//!
//!     epreuve-f5 poser CGROUP PROFONDEUR   attache et épingle, puis rend la main
//!     epreuve-f5 lire                      une ligne par application : id octets paquets
//!     epreuve-f5 couper ID [SECONDES]      coupe, avec ou sans échéance
//!     epreuve-f5 rendre ID
//!     epreuve-f5 cout                      nanosecondes et passages, si kernel.bpf_stats_enabled vaut 1
use std::error::Error;
use std::fs::File;
use std::path::Path;

use aya::maps::{HashMap, Map, MapData};
use aya::programs::links::FdLink;
use aya::programs::{CgroupAttachMode, CgroupSkb, CgroupSkbAttachType};
use aya::{EbpfLoader, include_bytes_aligned};

const EPINGLES: &str = "/sys/fs/bpf/abib-temoin";

/// Octets, paquets, dernier envoi : la structure `envoi` du noyau, trois `u64` sans remplissage.
type Envoi = [u64; 3];

type Resultat<T> = Result<T, Box<dyn Error>>;

fn poser(cgroup: &str, profondeur: u32) -> Resultat<()> {
    std::fs::create_dir_all(EPINGLES)?;
    let mut noyau = EbpfLoader::new()
        .default_map_pin_directory(EPINGLES)
        .override_global("PROFONDEUR", &profondeur, true)
        .load(include_bytes_aligned!(concat!(env!("OUT_DIR"), "/noyau.o")))?;
    let dossier = File::open(cgroup)?;
    for (nom, sens) in [("sortie", CgroupSkbAttachType::Egress), ("entree", CgroupSkbAttachType::Ingress)] {
        let programme: &mut CgroupSkb = noyau.program_mut(nom).ok_or("programme absent")?.try_into()?;
        programme.load()?;
        // Un lien bpf cohabite toujours avec d'autres ; le noyau refuse qu'on le redemande.
        let lien = programme.attach(&dossier, sens, CgroupAttachMode::Single)?;
        // Épinglé, le lien survit à ce processus (TEM-011).
        let lien: FdLink = programme.take_link(lien)?.try_into()?;
        lien.pin(Path::new(EPINGLES).join(nom))?;
    }
    Ok(())
}

fn table(nom: &str) -> Resultat<Map> {
    let donnees = MapData::from_pin(Path::new(EPINGLES).join(nom))?;
    Ok(if nom == "envois" { Map::LruHashMap(donnees) } else { Map::HashMap(donnees) })
}

fn main() -> Resultat<()> {
    let arguments: Vec<String> = std::env::args().skip(1).collect();
    match arguments.iter().map(String::as_str).collect::<Vec<_>>()[..] {
        ["poser", cgroup, profondeur] => poser(cgroup, profondeur.parse()?)?,
        ["lire"] => {
            let envois: HashMap<_, u64, Envoi> = table("envois")?.try_into()?;
            for ligne in envois.iter() {
                let (id, [octets, paquets, _]) = ligne?;
                println!("{id} {octets} {paquets}");
            }
        }
        ["couper", id, ref reste @ ..] => {
            let mut coupures: HashMap<_, u64, u64> = table("coupures")?.try_into()?;
            let fin = match reste.first() {
                None => 0,
                Some(secondes) => {
                    let uptime = std::fs::read_to_string("/proc/uptime")?;
                    let maintenant: f64 = uptime.split_whitespace().next().ok_or("uptime vide")?.parse()?;
                    std::time::Duration::from_secs_f64(maintenant + secondes.parse::<f64>()?)
                        .as_nanos()
                        .try_into()?
                }
            };
            coupures.insert(&id.parse::<u64>()?, &fin, 0)?;
        }
        ["rendre", id] => {
            let mut coupures: HashMap<_, u64, u64> = table("coupures")?.try_into()?;
            coupures.remove(&id.parse()?)?;
        }
        ["cout"] => {
            for programme in aya::programs::loaded_programs() {
                let programme = programme?;
                if let Some(nom @ ("sortie" | "entree")) = programme.name_as_str() {
                    println!("{nom} {} {}", programme.run_time().as_nanos(), programme.run_count());
                }
            }
        }
        _ => {
            return Err(
                "usage : poser CGROUP PROFONDEUR | lire | couper ID [SECONDES] | rendre ID | cout".into()
            );
        }
    }
    Ok(())
}

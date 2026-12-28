// SPDX-License-Identifier: GPL-3.0-or-later
//! Questions à CUPS, par sa prise locale. Lecture seule : les ordres passent par `cancel`, `lp` et `cupsenable`.
use std::collections::BTreeMap;
use std::io::{Read, Write};
use std::os::unix::net::UnixStream;
use std::time::Duration;

pub(crate) const IMPRIMANTES: u16 = 0x4002;
pub(crate) const TRAVAUX: u16 = 0x000a;
const UNE_IMPRIMANTE: u16 = 0x000b;

/// Un attribut et ses valeurs, en texte.
pub(crate) type Groupe = BTreeMap<String, Vec<String>>;

fn attribut(corps: &mut Vec<u8>, genre: u8, nom: &str, valeur: &[u8]) -> Option<()> {
    corps.push(genre);
    corps.extend(u16::try_from(nom.len()).ok()?.to_be_bytes());
    corps.extend(nom.as_bytes());
    corps.extend(u16::try_from(valeur.len()).ok()?.to_be_bytes());
    corps.extend(valeur);
    Some(())
}

fn question(operation: u16, chemin: &str, voulus: &[&str], compte: &str) -> Option<Vec<u8>> {
    let mut corps = vec![2, 0];
    corps.extend(operation.to_be_bytes());
    corps.extend([0, 0, 0, 1, 1]);
    attribut(&mut corps, 0x47, "attributes-charset", b"utf-8")?;
    attribut(&mut corps, 0x48, "attributes-natural-language", b"en")?;
    if operation != IMPRIMANTES {
        attribut(&mut corps, 0x45, "printer-uri", format!("ipp://localhost{chemin}").as_bytes())?;
    }
    if operation == TRAVAUX {
        attribut(&mut corps, 0x42, "requesting-user-name", compte.as_bytes())?;
        attribut(&mut corps, 0x22, "my-jobs", &[1])?;
    }
    for (i, nom) in voulus.iter().enumerate() {
        attribut(&mut corps, 0x44, if i == 0 { "requested-attributes" } else { "" }, nom.as_bytes())?;
    }
    corps.push(3);
    Some(corps)
}

/// Avance dans la réponse. `None` dès qu'elle est trop courte : rien n'est supposé.
struct Lecteur<'a>(&'a [u8]);

impl<'a> Lecteur<'a> {
    fn prendre(&mut self, n: usize) -> Option<&'a [u8]> {
        let (tete, reste) = self.0.split_at_checked(n)?;
        self.0 = reste;
        Some(tete)
    }

    fn octet(&mut self) -> Option<u8> {
        self.prendre(1)?.first().copied()
    }

    fn morceau(&mut self) -> Option<&'a [u8]> {
        let n = u16::from_be_bytes(self.prendre(2)?.try_into().ok()?);
        self.prendre(n.into())
    }
}

/// Les groupes d'imprimantes ou de travaux d'une réponse.
fn reponse(octets: &[u8]) -> Option<Vec<Groupe>> {
    let mut l = Lecteur(octets);
    l.prendre(2)?;
    // Sous 0x0100, c'est réussi. 0x0406 : rien à lister.
    let etat = u16::from_be_bytes(l.prendre(2)?.try_into().ok()?);
    if etat >= 0x0100 {
        return (etat == 0x0406).then(Vec::new);
    }
    l.prendre(4)?;
    let (mut groupes, mut dernier, mut garde) = (Vec::<Groupe>::new(), String::new(), false);
    loop {
        let genre = l.octet()?;
        if genre == 3 {
            return Some(groupes);
        }
        if genre < 0x10 {
            garde = genre == 2 || genre == 4;
            if garde {
                groupes.push(Groupe::new());
            }
            continue;
        }
        let nom = String::from_utf8_lossy(l.morceau()?).into_owned();
        if !nom.is_empty() {
            dernier = nom;
        }
        let brut = l.morceau()?;
        let valeur = match (genre, brut) {
            (0x21 | 0x23, &[a, b, c, d]) => i32::from_be_bytes([a, b, c, d]).to_string(),
            (0x22, &[v]) => (v != 0).to_string(),
            _ => String::from_utf8_lossy(brut).into_owned(),
        };
        if let Some(groupe) = groupes.last_mut().filter(|_| garde) {
            groupe.entry(dernier.clone()).or_default().push(valeur);
        }
    }
}

/// Le corps d'une réponse HTTP, entier ou en morceaux.
fn corps(http: &[u8]) -> Option<Vec<u8>> {
    let fin = http.windows(4).position(|f| f == b"\r\n\r\n")?;
    let (entete, reste) = http.split_at_checked(fin + 4)?;
    let entete = String::from_utf8_lossy(entete).to_lowercase();
    if !entete.lines().next()?.contains(" 200") {
        return None;
    }
    if !entete.contains("transfer-encoding: chunked") {
        return Some(reste.to_vec());
    }
    let (mut l, mut tout) = (Lecteur(reste), Vec::new());
    loop {
        let fin = l.0.windows(2).position(|f| f == b"\r\n")?;
        let taille = usize::from_str_radix(std::str::from_utf8(l.prendre(fin)?).ok()?.trim(), 16).ok()?;
        l.prendre(2)?;
        if taille == 0 {
            return Some(tout);
        }
        tout.extend(l.prendre(taille)?);
        l.prendre(2)?;
    }
}

pub(crate) fn demander(operation: u16, voulus: &[&str]) -> Option<Vec<Groupe>> {
    envoyer(operation, "/", voulus)
}

/// Ce qu'une imprimante déjà installée sait faire.
pub(crate) fn imprimante(nom: &str, voulus: &[&str]) -> Option<Groupe> {
    let simple = nom.chars().all(|c| c.is_ascii_alphanumeric() || "_-.".contains(c));
    let chemin = simple.then(|| format!("/printers/{nom}"))?;
    envoyer(UNE_IMPRIMANTE, &chemin, voulus)?.into_iter().next()
}

fn envoyer(operation: u16, chemin: &str, voulus: &[&str]) -> Option<Vec<Groupe>> {
    let question = question(operation, chemin, voulus, &std::env::var("USER").unwrap_or_default())?;
    let mut prise = UnixStream::connect("/run/cups/cups.sock").ok()?;
    prise.set_read_timeout(Some(Duration::from_secs(5))).ok()?;
    let entete = format!(
        "POST {chemin} HTTP/1.1\r\nHost: localhost\r\nContent-Type: application/ipp\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",
        question.len()
    );
    prise.write_all(entete.as_bytes()).ok()?;
    prise.write_all(&question).ok()?;
    let mut http = Vec::new();
    #[expect(
        clippy::let_underscore_must_use,
        reason = "une réponse coupée se lit : le lecteur dira si elle est entière"
    )]
    let _ = prise.take(4_000_000).read_to_end(&mut http);
    reponse(&corps(&http)?)
}

#[cfg(test)]
mod essais {
    use super::*;

    #[test]
    fn une_reponse_coupee_ne_ment_pas() {
        let mut r = vec![2, 0, 0, 0, 0, 0, 0, 1, 1];
        attribut(&mut r, 0x47, "attributes-charset", b"utf-8").unwrap();
        r.push(2);
        attribut(&mut r, 0x21, "job-id", &12_i32.to_be_bytes()).unwrap();
        attribut(&mut r, 0x44, "job-state-reasons", b"a").unwrap();
        attribut(&mut r, 0x44, "", b"b").unwrap();
        r.push(3);
        let lu = reponse(&r).unwrap();
        assert_eq!(lu.len(), 1);
        assert_eq!(lu[0]["job-id"], ["12"]);
        assert_eq!(lu[0]["job-state-reasons"], ["a", "b"]);
        for n in 0..r.len() {
            assert_eq!(reponse(&r[..n]), None);
        }
    }

    #[test]
    fn un_corps_en_morceaux() {
        let http = b"HTTP/1.1 200 OK\r\nTransfer-Encoding: chunked\r\n\r\n3\r\nabc\r\n2\r\nde\r\n0\r\n\r\n";
        assert_eq!(corps(http).unwrap(), b"abcde");
        assert_eq!(corps(b"HTTP/1.1 403 Forbidden\r\n\r\nx"), None);
    }
}

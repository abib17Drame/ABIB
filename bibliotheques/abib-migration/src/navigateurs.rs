// SPDX-License-Identifier: MPL-2.0
//! Quels navigateurs servaient sur l'ancien système. Leur dossier est constaté, jamais ouvert (MIG-003).
use std::path::Path;

use crate::Compte;

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Navigateur {
    Chrome,
    Edge,
    Firefox,
    Brave,
    Opera,
    Safari,
}

/// Sous Windows, macOS et Linux.
const DOSSIERS: [(Navigateur, &[&str]); 6] = [
    (
        Navigateur::Chrome,
        &[
            "AppData/Local/Google/Chrome/User Data",
            "Library/Application Support/Google/Chrome",
            ".config/google-chrome",
        ],
    ),
    (
        Navigateur::Edge,
        &[
            "AppData/Local/Microsoft/Edge/User Data",
            "Library/Application Support/Microsoft Edge",
            ".config/microsoft-edge",
        ],
    ),
    (
        Navigateur::Firefox,
        &[
            "AppData/Roaming/Mozilla/Firefox/Profiles",
            "Library/Application Support/Firefox/Profiles",
            ".mozilla/firefox",
        ],
    ),
    (
        Navigateur::Brave,
        &[
            "AppData/Local/BraveSoftware/Brave-Browser/User Data",
            "Library/Application Support/BraveSoftware/Brave-Browser",
            ".config/BraveSoftware/Brave-Browser",
        ],
    ),
    (
        Navigateur::Opera,
        &[
            "AppData/Roaming/Opera Software/Opera Stable",
            "Library/Application Support/com.operasoftware.Opera",
            ".config/opera",
        ],
    ),
    (Navigateur::Safari, &["Library/Safari"]),
];

pub fn navigateurs(compte: &Compte) -> Vec<Navigateur> {
    let maison = compte.dossiers.iter().find_map(|(_, d)| {
        d.ancestors().find(|a| a.file_name().is_some_and(|n| n.to_string_lossy() == compte.nom))
    });
    let la = |maison: &Path, dossiers: &[&str]| dossiers.iter().any(|d| maison.join(d).is_dir());
    let tous = DOSSIERS.iter().filter(|(_, d)| maison.is_some_and(|m| la(m, d)));
    tous.map(|(n, _)| *n).collect()
}

#[cfg(test)]
mod essais {
    use super::*;
    use crate::comptes;

    #[test]
    fn mig_003_un_navigateur_se_constate_sans_etre_lu() {
        use std::os::unix::fs::PermissionsExt;
        let l = std::env::temp_dir().join(format!("abib-navigateurs-{}", std::process::id()));
        let chrome = l.join("Users/Awa/AppData/Local/Google/Chrome/User Data");
        std::fs::create_dir_all(&chrome).unwrap();
        std::fs::create_dir_all(l.join("Users/Awa/OneDrive/Documents")).unwrap();
        std::fs::write(chrome.join("Login Data"), "secret").unwrap();
        // Un dossier fermé suffit à prouver que rien n'y est lu, sauf pour l'administrateur.
        std::fs::set_permissions(&chrome, std::fs::Permissions::from_mode(0o000)).unwrap();
        let trouves = navigateurs(&comptes(&l)[0]);
        std::fs::set_permissions(&chrome, std::fs::Permissions::from_mode(0o700)).unwrap();
        std::fs::remove_dir_all(l).unwrap();
        assert_eq!(trouves, [Navigateur::Chrome]);
    }
}

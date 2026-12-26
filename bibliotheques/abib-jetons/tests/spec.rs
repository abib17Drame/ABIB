// SPDX-License-Identifier: MPL-2.0
//! Compare chaque valeur à `specs/03-design/jetons.md`.
#![cfg(test)]

use abib_jetons::{
    Ambiance, Contraste, Couleur, Duree, EchelleTexte, Espace, Filet, Hachures, Palette, Pointage, Rayon,
    Ressort, Style, hauteur_barre, hauteur_controle, palette,
};

const SPEC: &str = include_str!("../../../specs/03-design/jetons.md");

fn jetons(p: &Palette) -> [(&'static str, Couleur); 15] {
    [
        ("fond", p.fond),
        ("fond-forme", p.fond_forme),
        ("plan", p.plan),
        ("champ", p.champ),
        ("encre", p.encre),
        ("encre-2", p.encre_2),
        ("trait", p.trait_),
        ("ici", p.ici),
        ("sort", p.sort),
        ("irreversible", p.irreversible),
        ("barre", p.barre),
        ("barre-texte", p.barre_texte),
        ("barre-sort", p.barre_sort),
        ("barre-forme", p.barre_forme),
        ("sur-ici", p.sur_ici),
    ]
}

fn jeton(p: &Palette, nom: &str) -> Couleur {
    jetons(p).into_iter().find(|(n, _)| *n == nom).unwrap_or_else(|| panic!("jeton inconnu : {nom}")).1
}

fn hexa(c: Couleur) -> String {
    let [r, v, b] = c.rvb();
    format!("#{r:02X}{v:02X}{b:02X}")
}

/// Lignes du tableau qui suit `titre`, cellules nettoyées, en-tête retiré.
fn tableau(titre: &str) -> Vec<Vec<String>> {
    let (_, suite) = SPEC.split_once(titre).unwrap_or_else(|| panic!("titre absent : {titre}"));
    suite
        .lines()
        .skip_while(|l| !l.starts_with('|'))
        .take_while(|l| l.starts_with('|'))
        .skip(2)
        .map(|l| l.trim_matches('|').split(" | ").map(|c| c.trim().replace('`', "")).collect())
        .collect()
}

#[test]
fn couleurs_identiques_a_la_spec() {
    let lignes = tableau("## Couleurs");
    assert_eq!(lignes.len(), 15);
    for l in lignes {
        for (ambiance, attendu) in [(Ambiance::Jour, &l[1]), (Ambiance::Nuit, &l[2])] {
            let obtenu = hexa(jeton(palette(ambiance, Contraste::Normal), &l[0]));
            assert_eq!(&obtenu, attendu, "{} {ambiance:?}", l[0]);
        }
    }
}

#[test]
fn contraste_eleve_identique_a_la_spec_et_rien_d_autre_ne_change() {
    let lignes = tableau("### Contraste élevé");
    assert_eq!(lignes.len(), 4);
    for (i, ambiance) in [Ambiance::Jour, Ambiance::Nuit].into_iter().enumerate() {
        let (normal, eleve) = (palette(ambiance, Contraste::Normal), palette(ambiance, Contraste::Eleve));
        for (nom, couleur) in jetons(eleve) {
            let attendu = match lignes.iter().find(|l| l[0] == nom) {
                Some(l) if l[i + 1].starts_with("valeur d'") => hexa(normal.encre),
                Some(l) => l[i + 1].clone(),
                None => hexa(jeton(normal, nom)),
            };
            assert_eq!(hexa(couleur), attendu, "{nom} {ambiance:?}");
        }
    }
}

#[test]
fn contrastes_annonces_exacts_et_au_dessus_du_seuil() {
    let lignes = tableau("### Contrastes mesurés");
    assert_eq!(lignes.len(), 4);
    for l in lignes {
        let seuil: f64 = l[3].replace(',', ".").parse().unwrap();
        for (ambiance, cellule) in [(Ambiance::Jour, &l[1]), (Ambiance::Nuit, &l[2])] {
            let p = palette(ambiance, Contraste::Normal);
            let annonces: Vec<_> = cellule.split(" · ").collect();
            assert_eq!(annonces.len(), 3);
            for (annonce, fond) in annonces.into_iter().zip([p.fond, p.plan, p.champ]) {
                let rapport = jeton(p, &l[0]).contraste(fond);
                assert_eq!(format!("{rapport:.1}").replace('.', ","), annonce, "{} {ambiance:?}", l[0]);
                assert!(rapport >= seuil, "{} {ambiance:?} : {rapport:.2} < {seuil}", l[0]);
            }
        }
    }
}

#[test]
fn contrastes_cites_dans_le_texte() {
    let (jour, nuit) =
        (palette(Ambiance::Jour, Contraste::Normal), palette(Ambiance::Nuit, Contraste::Normal));
    for (a, b, attendu) in [
        (jour.encre, jour.fond, "11,7"),
        (jour.encre, jour.plan, "15,5"),
        (nuit.encre, nuit.fond, "16,3"),
        (nuit.encre, nuit.plan, "14,1"),
        (jour.sur_ici, jour.ici, "10,7"),
        (jour.barre_sort, jour.barre, "7,9"),
        (jour.ici, jour.plan, "1,5"),
    ] {
        assert!(SPEC.contains(attendu));
        assert_eq!(format!("{:.1}", a.contraste(b)).replace('.', ","), attendu);
    }
}

#[test]
fn jet_005_contraste_eleve_a_sept_et_filets_a_deux() {
    for ambiance in [Ambiance::Jour, Ambiance::Nuit] {
        let p = palette(ambiance, Contraste::Eleve);
        for (nom, texte) in jetons(p) {
            let fonds: &[Couleur] = match nom {
                "encre" | "encre-2" | "trait" | "sort" | "irreversible" => &[p.fond, p.plan, p.champ],
                "barre-texte" | "barre-sort" => &[p.barre],
                "sur-ici" => &[p.ici],
                _ => &[],
            };
            for fond in fonds {
                let rapport = texte.contraste(*fond);
                assert!(rapport >= 7.0, "{nom} {ambiance:?} : {rapport:.2}");
            }
        }
    }
    assert_eq!(Filet::Normal.px(Contraste::Eleve), 2);
    assert_eq!(Filet::Normal.px(Contraste::Normal), 1);
    assert_eq!(Filet::Focus.px(Contraste::Normal), 2);
}

#[test]
fn styles_identiques_a_la_spec() {
    let lignes = tableau("## Typographie");
    let noms = ["titre", "section", "texte", "texte-fort", "note", "barre", "mesure"];
    assert_eq!(lignes.len(), noms.len());
    for ((l, style), nom) in lignes.iter().zip(Style::TOUS).zip(noms) {
        let s = style.valeurs();
        let largeur = f64::from(s.largeur_millieme) / 10.0;
        let graisse = if s.chiffres_alignes { format!("{}, tnum", s.graisse) } else { s.graisse.to_string() };
        assert_eq!(
            &l[..4],
            [
                nom.to_owned(),
                format!("{largeur} %").replace('.', ","),
                graisse,
                format!("{} / {}", s.taille_px, s.ligne_px),
            ]
        );
    }
}

#[test]
fn mesures_identiques_a_la_spec() {
    let lignes = tableau("## Espace, forme, durée");
    let valeur = |nom: &str| lignes.iter().find(|l| l[0] == nom).unwrap()[1].clone();
    let liste = |v: Vec<String>| v.join(", ");

    assert_eq!(valeur("Espaces"), liste(Espace::TOUS.iter().map(|e| e.px().to_string()).collect()));
    let durees = liste(Duree::TOUTES.iter().map(|d| d.duree().as_millis().to_string()).collect());
    assert_eq!(valeur("Durées"), format!("{durees} ms"));
    assert_eq!(
        valeur("Rayons"),
        format!(
            "{} ancré, {} contrôle, {} détachable",
            Rayon::Ancre.px(),
            Rayon::Controle.px(),
            Rayon::Detachable.px()
        )
    );
    assert_eq!(
        valeur("Hauteurs de contrôle"),
        format!(
            "{} (souris), {} (tactile)",
            hauteur_controle(Pointage::Souris),
            hauteur_controle(Pointage::Tactile)
        )
    );
    let h = Hachures::SIGNE;
    assert!(
        valeur("Hachures")
            .starts_with(&format!("bandes de {}, pas de {}, à {}°", h.bande_px, h.pas_px, h.angle_degres))
    );
}

#[test]
fn compact_retire_quatre_sans_passer_sous_28() {
    let compact = hauteur_controle(Pointage::SourisCompacte);
    assert_eq!(compact, hauteur_controle(Pointage::Souris) - 4);
    assert!(compact >= 28);
}

#[test]
fn barre_suit_le_texte_au_dessus_de_cent() {
    for (echelle, attendu) in [(0, 40), (80, 40), (100, 40), (101, 40), (125, 50), (200, 80), (900, 80)] {
        assert_eq!(hauteur_barre(EchelleTexte::pour_cent(echelle)), attendu, "{echelle} %");
    }
}

#[test]
fn ressorts_identiques_a_la_spec_et_depassement_exact() {
    let lignes = tableau("### Ressorts");
    assert_eq!(lignes.len(), Ressort::TOUS.len());
    for ((l, ressort), nom) in lignes.iter().zip(Ressort::TOUS).zip(["net", "souple", "vif"]) {
        let z: f64 = ressort.amortissement();
        let depassement =
            if z < 1.0 { 100.0 * (-std::f64::consts::PI * z / (1.0 - z * z).sqrt()).exp() } else { 0.0 };
        let depassement = if z < 1.0 { format!("{depassement:.1} %") } else { "0 %".to_owned() };
        let attendu = [
            nom.to_owned(),
            format!("{} ms", ressort.reponse().as_millis()),
            format!("{z:.2}").replace('.', ","),
            depassement.replace('.', ","),
        ];
        assert_eq!(&l[..4], attendu);
    }
}

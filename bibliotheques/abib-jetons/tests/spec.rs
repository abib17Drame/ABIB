// SPDX-License-Identifier: MPL-2.0
//! Compare chaque valeur à `specs/03-design/jetons.md`, corrigé par les ADR-016 et 044.
#![cfg(test)]

use abib_jetons::{
    Ambiance, Contraste, Couleur, Duree, ECART_GOUTTE, EchelleTexte, Espace, Filet, Hachures, Matiere,
    Palette, Pointage, Rayon, Ressort, Style, Teinte, hauteur_barre, hauteur_controle, palette,
};

const SPEC: &str = include_str!("../../../specs/03-design/jetons.md");
const GOUTTE: &str = include_str!("../../../specs/04-fonctions/goutte.md");
const DECISIONS: &str = include_str!("../../../specs/01-architecture/decisions.md");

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
    tableau_de(SPEC, titre)
}

/// La valeur d'un ADR pour un jeton ou une mesure, quand il en donne une.
fn corrige(table: &str, nom: &str) -> Option<Vec<String>> {
    tableau_de(DECISIONS, table).into_iter().find(|l| l[0] == nom)
}

fn tableau_de(texte: &str, titre: &str) -> Vec<Vec<String>> {
    let debut = texte.find(titre).unwrap_or_else(|| panic!("titre absent : {titre}"));
    let debut = texte[..debut].rfind('\n').map_or(0, |i| i + 1);
    texte[debut..]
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
    assert_eq!(tableau_de(DECISIONS, "| Valeur ADR-016").len(), 9);
    for l in lignes {
        let l =
            corrige("| Valeur ADR-044", &l[0]).or_else(|| corrige("| Valeur ADR-016", &l[0])).unwrap_or(l);
        for (ambiance, attendu) in [(Ambiance::Jour, &l[1]), (Ambiance::Nuit, &l[2])] {
            let obtenu = hexa(jeton(palette(ambiance, Contraste::Normal), &l[0]));
            assert_eq!(&obtenu, attendu, "{} {ambiance:?}", l[0]);
        }
    }
    let ombre = corrige("| Valeur ADR-044", "ombre").unwrap();
    for (ambiance, attendu) in [(Ambiance::Jour, &ombre[1]), (Ambiance::Nuit, &ombre[2])] {
        assert_eq!(&hexa(palette(ambiance, Contraste::Normal).ombre), attendu);
    }
}

/// ADR-044 : tout clair ou tout sombre. Aucune surface ne garde l'autre thème.
#[test]
fn toutes_les_surfaces_suivent_le_theme() {
    let blanc = palette(Ambiance::Jour, Contraste::Normal).champ;
    for contraste in [Contraste::Normal, Contraste::Eleve] {
        for (ambiance, clair) in [(Ambiance::Jour, true), (Ambiance::Nuit, false)] {
            let p = palette(ambiance, contraste);
            for (nom, fond) in jetons(p)
                .into_iter()
                .filter(|(n, _)| ["fond", "fond-forme", "plan", "champ", "barre", "barre-forme"].contains(n))
            {
                assert_eq!(fond.contraste(blanc) < 2.0, clair, "{nom} {ambiance:?}");
            }
        }
    }
}

#[test]
fn le_theme_change_en_fondu_entre_deux_palettes() {
    let (jour, nuit) =
        (palette(Ambiance::Jour, Contraste::Normal), palette(Ambiance::Nuit, Contraste::Normal));
    assert_eq!(jour.vers(nuit, 0.0), *jour);
    assert_eq!(jour.vers(nuit, 1.0), *nuit);
    let milieu = jour.vers(nuit, 0.5);
    assert!(milieu.plan != jour.plan && milieu.plan != nuit.plan);
}

#[test]
fn contraste_eleve_identique_a_la_spec_et_rien_d_autre_ne_change() {
    let mut lignes = tableau("### Contraste élevé");
    assert_eq!(lignes.len(), 4);
    lignes.extend(tableau_de(DECISIONS, "| Contraste élevé ADR-044"));
    assert_eq!(lignes.len(), 5);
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
fn contrastes_au_dessus_du_seuil() {
    let lignes = tableau("### Contrastes mesurés");
    assert_eq!(lignes.len(), 4);
    for l in lignes {
        let seuil: f64 = l[3].replace(',', ".").parse().unwrap();
        for ambiance in [Ambiance::Jour, Ambiance::Nuit] {
            let p = palette(ambiance, Contraste::Normal);
            for (nom, fond) in [("plan", p.plan), ("champ", p.champ)] {
                let rapport = jeton(p, &l[0]).contraste(fond);
                assert!(rapport >= seuil, "{} sur {nom} {ambiance:?} : {rapport:.2} < {seuil}", l[0]);
            }
            for (texte, fond) in [
                (p.encre, p.plan),
                (p.encre, p.champ),
                (p.sur_ici, p.ici),
                (p.barre_texte, p.barre),
                (p.barre_sort, p.barre),
            ] {
                assert!(texte.contraste(fond) >= 4.5);
            }
        }
    }
    let jour = palette(Ambiance::Jour, Contraste::Normal);
    assert!(DECISIONS.contains("Un texte blanc sur `sort` de jour donne 5,1"));
    assert_eq!(format!("{:.1}", jour.champ.contraste(jour.sort)), "5.1");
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

/// Absents de `jetons.md` : le prototype apporte l'un, l'ADR-090 l'autre.
#[test]
fn styles_identiques_aux_decisions() {
    for (nom, style) in [("page", Style::Page), ("recherche", Style::Recherche)] {
        let s = style.valeurs();
        let dit = format!("`{nom}` : {} / {}, graisse {}", s.taille_px, s.ligne_px, s.graisse);
        assert!(DECISIONS.contains(&dit), "{dit}");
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
    let decision = |nom: &str| corrige("| Mesure ADR-016", nom).unwrap()[1].clone();
    let [ancre, controle, fenetre] = [Rayon::Ancre, Rayon::Controle, Rayon::Fenetre].map(Rayon::px);
    let debut = format!("{ancre} ancré, {controle} contrôle, {fenetre} fenêtre");
    assert!(decision("Rayons").starts_with(&debut), "{debut}");
    // L'ADR-081 remplace la Barre flottante de l'ADR-016.
    let matiere = |nom: &str| corrige("| Mesure ADR-081", nom).unwrap()[1].clone();
    assert_eq!(matiere("Barre"), format!("{}, au bord", hauteur_barre(EchelleTexte::NORMALE)));
    assert_eq!(matiere("Écart"), format!("{ECART_GOUTTE} sous une goutte posée"));
    let [recherche, volet, avis] = [Rayon::Recherche, Rayon::Volet, Rayon::Avis].map(Rayon::px);
    assert_eq!(matiere("Rayons"), format!("{recherche} Recherche, {volet} volet, {avis} avis"));
    let ample = Ressort::Ample;
    assert_eq!(
        decision("ample"),
        format!("{} ms, {:.2}", ample.reponse().as_millis(), ample.amortissement()).replace('.', ",")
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
    for (echelle, attendu) in [(0, 56), (80, 56), (100, 56), (101, 57), (125, 70), (200, 112), (900, 112)] {
        assert_eq!(hauteur_barre(EchelleTexte::pour_cent(echelle)), attendu, "{echelle} %");
    }
}

#[test]
fn ressorts_identiques_a_la_spec_et_depassement_exact() {
    let lignes = tableau("### Ressorts");
    assert_eq!(lignes.len() + 1, Ressort::TOUS.len(), "`ample` vient de l'ADR-016");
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

#[test]
fn rvba_garde_la_teinte_et_borne_l_opacite() {
    let encre = abib_jetons::palette(Ambiance::Jour, Contraste::Normal).ici;
    let [r, v, b, a] = encre.rvba(2.0);
    assert_eq!([r, v, b].map(|c| (c * 255.0).round() as u8), encre.rvb());
    assert_eq!(a, 1.0);
}

#[test]
fn gou_les_sept_ambiances_et_les_sept_couleurs_sont_celles_de_la_spec() {
    let lignes = tableau_de(GOUTTE, "| Ambiance | c1 |");
    assert_eq!(lignes.len(), Matiere::TOUTES.len());
    for (l, m) in lignes.iter().zip(Matiere::TOUTES) {
        assert_eq!(l[0].to_lowercase(), m.nom());
        let r = m.reflets();
        let lus = [r.c1, r.c2, r.plan_nuit, r.plan_jour, r.fond_nuit, r.fond_jour].map(hexa);
        assert_eq!(l[1..], lus, "{}", m.nom());
        assert_eq!(Matiere::nommee(m.nom()), Some(*m));
    }
    let phrase = GOUTTE.lines().find(|l| l.starts_with("Encre `#0D1B24` posée dessus")).unwrap();
    for t in Teinte::TOUTES {
        assert!(phrase.contains(&format!("{} `{}`", t.nom(), hexa(t.couleur()))), "{}", t.nom());
    }
}

#[test]
fn gou_009_l_encre_se_lit_sur_les_sept_couleurs_et_les_quatorze_plans() {
    let (jour, nuit) =
        (palette(Ambiance::Jour, Contraste::Normal), palette(Ambiance::Nuit, Contraste::Normal));
    for t in Teinte::TOUTES {
        assert!(jour.sur_ici.contraste(t.couleur()) >= 7.0, "{}", t.nom());
    }
    for m in Matiere::TOUTES {
        let r = m.reflets();
        assert!(
            jour.encre.contraste(r.plan_jour) >= 7.0 && jour.encre_2.contraste(r.plan_jour) >= 4.5,
            "{}",
            m.nom()
        );
        assert!(
            nuit.encre.contraste(r.plan_nuit) >= 7.0 && nuit.encre_2.contraste(r.plan_nuit) >= 4.5,
            "{}",
            m.nom()
        );
    }
}

/// GOU-S7, GOU-S8 : 98 combinaisons. Le texte de la Barre et le bleu s'y lisent, et le bleu et le rouge n'ont pas bougé.
#[test]
fn gou_s8_le_bleu_et_le_rouge_ne_suivent_aucun_choix() {
    for ambiance in [Ambiance::Jour, Ambiance::Nuit] {
        let table = palette(ambiance, Contraste::Normal);
        for (m, t) in Matiere::TOUTES.iter().flat_map(|m| Teinte::TOUTES.iter().map(move |t| (*m, *t))) {
            let p = table.habillee(ambiance, Contraste::Normal, m, t);
            let nom = format!("{ambiance:?} {} {}", m.nom(), t.nom());
            assert_eq!(
                (p.sort, p.barre_sort, p.irreversible),
                (table.sort, table.barre_sort, table.irreversible),
                "{nom}"
            );
            assert!(p.ici != p.sort && p.ici != p.barre_sort && p.ici != p.irreversible, "{nom}");
            assert!(p.barre_sort.contraste(p.barre) >= 4.5, "{nom} : le bleu sur la Barre");
            assert!(p.barre_texte.contraste(p.barre) >= 7.0, "{nom} : le texte de la Barre");
        }
    }
}

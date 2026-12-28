// SPDX-License-Identifier: GPL-3.0-or-later
//! La matière, vue de dehors : ses pixels.
#![allow(clippy::indexing_slicing, reason = "un essai qui sort de l'image doit échouer")]
use abib_jetons::{Ambiance, Contraste, Matiere, Teinte, palette};
use abib_matiere::{Fond, Goutte, Habit, LISERE, Lumiere, Scene, Zone, peindre};

const L: usize = 800;
const H: usize = 480;

fn scene(levee: Option<f32>) -> Scene {
    Scene {
        largeur: 800.0,
        hauteur: 480.0,
        en_haut: false,
        bande: 56.0,
        vague: (0.0, 0.0),
        goutte: levee.map(|levee| Goutte {
            x: 200.0,
            y: 116.0,
            l: 400.0,
            h: 300.0,
            rayon: 26.0,
            levee,
            pleine: false,
        }),
    }
}

fn habit(matiere: Matiere, contraste: Contraste) -> Habit {
    let nuit = palette(Ambiance::Nuit, contraste);
    let palette = nuit.habillee(Ambiance::Nuit, contraste, matiere, Teinte::default());
    Habit { palette, contraste, matiere, lumiere: Lumiere::a(12 * 60), reflets: true }
}

fn image(scene: &Scene, habit: &Habit, fond: Option<&Fond>) -> Vec<[u8; 4]> {
    let zone = Zone { x: 0, y: 0, l: L, h: H };
    peindre(scene, habit, fond, zone, 1.0).as_chunks::<4>().0.to_vec()
}

fn rose() -> Fond {
    Fond { l: L, h: H, rvb: [250, 40, 160].repeat(L * H) }
}

/// GOU-024 : là où un texte se pose, la matière est un aplat, avec ou sans fond derrière.
#[test]
fn gou_s7_le_milieu_est_calme_dans_chaque_ambiance() {
    let s = scene(Some(1.0));
    for matiere in Matiere::TOUTES {
        let habit = habit(*matiere, Contraste::Normal);
        let [r, v, b, _] = habit.palette.barre.rvba(1.0).map(|c| (c * 255.0).round() as u8);
        let pixels = image(&s, &habit, Some(&rose()));
        for y in 0..H {
            for x in 0..L {
                if s.distance(x as f32 + 0.5, y as f32 + 0.5) < -LISERE {
                    assert_eq!(pixels[y * L + x], [r, v, b, 255], "{matiere:?} {x} {y}");
                }
            }
        }
    }
}

/// Le fond se voit replié dans le bord, et disparaît quand une fenêtre est derrière.
#[test]
fn gou_s11_le_bord_montre_le_fond_seulement_s_il_est_donne() {
    let (s, habit) = (scene(None), habit(Matiere::default(), Contraste::Normal));
    let bord = (H - 56 + 3) * L + L / 2;
    let avec = image(&s, &habit, Some(&rose()))[bord];
    let sans = image(&s, &habit, None)[bord];
    assert!(avec[0] > sans[0].saturating_add(40), "{avec:?} {sans:?}");
    assert_eq!((avec[3], sans[3]), (255, 255), "jamais de flou ni de transparence");
}

#[test]
fn une_goutte_posee_est_detachee_et_une_goutte_qui_sort_tient_a_la_bande() {
    let h = habit(Matiere::default(), Contraste::Normal);
    let entre = 420 * L + L / 2;
    assert!(image(&scene(Some(1.0)), &h, None)[entre][3] < 255);
    assert_eq!(image(&scene(Some(0.3)), &h, None)[entre][3], 255);
}

/// GOU-012 : en contraste élevé, ni ombre ni reflet. Un filet, puis l'aplat.
#[test]
fn gou_012_le_contraste_eleve_n_a_ni_ombre_ni_reflet() {
    let h = habit(Matiere::Nacre, Contraste::Eleve);
    let couleur = |c: abib_jetons::Couleur| {
        let [r, v, b, _] = c.rvba(1.0).map(|c| (c * 255.0).round() as u8);
        [r, v, b]
    };
    let permises = [couleur(h.palette.barre), couleur(h.palette.barre_texte)];
    for p in image(&scene(Some(1.0)), &h, Some(&rose())) {
        assert!(p[3] == 0 || permises.contains(&[p[0], p[1], p[2]]), "{p:?}");
    }
}

/// Une fenêtre derrière la goutte : son bord ne montre plus le fond, et celui de la bande le montre encore (GOU-021).
#[test]
fn gou_s11_une_goutte_devant_une_fenetre_garde_une_matiere_pleine() {
    let habit = habit(Matiere::default(), Contraste::Normal);
    let mut s = scene(Some(1.0));
    let vus = |s: &Scene| {
        let i = image(s, &habit, Some(&rose()));
        [i[260 * L + 203], i[(H - 56 + 3) * L + 100]]
    };
    let vitre = vus(&s);
    s.goutte = s.goutte.map(|g| Goutte { pleine: true, ..g });
    let pleine = vus(&s);
    assert!(vitre[0][0] > pleine[0][0].saturating_add(40), "{vitre:?} {pleine:?}");
    assert_eq!(vitre[1], pleine[1]);
}

/// Sans ses reflets, la matière garde exactement sa forme : la même opacité partout (GOU-004, GOU-017).
#[test]
fn gou_s3_sans_reflets_la_forme_ne_change_pas() {
    let (s, complet) = (scene(Some(0.6)), habit(Matiere::Mercure, Contraste::Normal));
    let leger = Habit { reflets: false, ..complet };
    let (a, b) = (image(&s, &complet, Some(&rose())), image(&s, &leger, Some(&rose())));
    assert!(a.iter().zip(&b).all(|(a, b)| a[3] == b[3]));
    assert_ne!(a, b);
}

/// Une seule lumière : le matin elle vient de gauche, le soir de droite, et la nuit elle ne bouge pas (GOU-022).
#[test]
fn gou_s12_la_lumiere_suit_l_heure() {
    assert!(Lumiere::a(8 * 60).x < 0.0 && Lumiere::a(17 * 60).x > 0.0);
    assert!(Lumiere::a(8 * 60).chaleur > Lumiere::a(12 * 60).chaleur);
    assert_eq!(Lumiere::a(23 * 60), Lumiere::a(3 * 60));
    assert_eq!(Lumiere::a(12 * 60), Lumiere::a(12 * 60 + 4), "au repos, rien ne se recalcule chaque minute");
}

/// Deux morceaux qui se touchent rendent la même chose qu'une seule image.
#[test]
fn deux_morceaux_se_raccordent() {
    let (s, h) = (scene(Some(0.6)), habit(Matiere::Mercure, Contraste::Normal));
    let morceau = |y, haut| peindre(&s, &h, Some(&rose()), Zone { x: 0, y, l: L, h: haut }, 1.0);
    let mut cousue = morceau(0, 380);
    cousue.extend(morceau(380, 100));
    assert_eq!(cousue, peindre(&s, &h, Some(&rose()), Zone { x: 0, y: 0, l: L, h: H }, 1.0));
}

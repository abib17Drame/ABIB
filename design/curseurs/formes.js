// SPDX-License-Identifier: GPL-3.0-or-later
// La souris d'ABIB, dessinée : une lame d'encre bordée de clair, et le demi-disque soufre du Cran (ADR-045).
//
// Chaque forme tient dans un carré de 32. Les valeurs de couleur sont celles des jetons.
'use strict';

const ENCRE = '#0C151C';
const HAUT = '#33475A';
const CLAIR = '#FFFFFF';
const SOUFRE = '#FFC800';
const SOUFRE_HAUT = '#FFDD55';

const DEFS = `<defs>
  <linearGradient id="lame" x1="0" y1="0" x2="0.75" y2="1"><stop offset="0" stop-color="${HAUT}"/><stop offset="0.62" stop-color="${ENCRE}"/></linearGradient>
  <linearGradient id="or" x1="0" y1="0" x2="0.4" y2="1"><stop offset="0" stop-color="${SOUFRE_HAUT}"/><stop offset="0.6" stop-color="${SOUFRE}"/></linearGradient>
  <filter id="ombre" x="-40%" y="-40%" width="180%" height="190%"><feDropShadow dx="0.5" dy="1.1" stdDeviation="0.95" flood-color="#061018" flood-opacity="0.42"/></filter>
</defs>`;

// Un bord clair autour de la forme entière, puis la matière : lisible sur tout fond.
const plein = (d, matiere = 'lame', bord = 2.6) =>
  `<path d="${d}" fill="${CLAIR}" stroke="${CLAIR}" stroke-width="${bord}" stroke-linejoin="round"/>` +
  `<path d="${d}" fill="url(#${matiere})" stroke="url(#${matiere})" stroke-width="0.5" stroke-linejoin="round"/>`;
const trait = (d, large = 2, couleur = ENCRE) =>
  `<path d="${d}" fill="none" stroke="${CLAIR}" stroke-width="${large + 2.2}" stroke-linecap="round" stroke-linejoin="round"/>` +
  `<path d="${d}" fill="none" stroke="${couleur}" stroke-width="${large}" stroke-linecap="round" stroke-linejoin="round"/>`;
const tourne = (angle, dedans, x = 16, y = 16) => `<g transform="rotate(${angle} ${x} ${y})">${dedans}</g>`;
const perle = (x = 16, y = 16, r = 2.1) =>
  `<circle cx="${x}" cy="${y}" r="${r + 1.1}" fill="${CLAIR}"/><circle cx="${x}" cy="${y}" r="${r}" fill="url(#or)"/>`;

// La lame : une pointe franche, des flancs à peine galbés, une encoche où se loge le demi-disque.
const LAME = 'M6 4.4 Q5.6 13.6 6.3 21.6 Q6.6 23 7.8 22 L11.6 18.1 Q12.1 17.6 12.9 17.5 L18.5 17 Q20 16.8 19 15.7 Q13 9 6 4.4 Z';
// L'arête prend la lumière, comme le Cran du bureau.
const ARETE = '<path d="M7.1 6.7 Q6.9 13.6 7.4 20.2" fill="none" stroke="#8FA6B8" stroke-opacity="0.55" stroke-width="0.6" stroke-linecap="round"/>';
const demi = (x, y, r, angle) => tourne(angle, plein(`M${x - r} ${y} A${r} ${r} 0 0 0 ${x + r} ${y} Z`, 'or', 2.2), x, y);
const lame = plein(LAME) + ARETE;
const POINTE = [5, 3];

const fleche = (y, sens) => {
  const p = y + 5.2 * sens;
  return `M16 ${y} L20.6 ${p} L11.4 ${p} Z`;
};
const double = (angle) =>
  tourne(angle, trait('M16 9 L16 23', 2.4) + plein(fleche(4.6, 1)) + plein(fleche(27.4, -1)) +
    `<path d="M16 9 L16 23" stroke="${ENCRE}" stroke-width="2.4"/>`) + perle();
const badge = (dedans) =>
  `<circle cx="21.4" cy="22.6" r="6.6" fill="${CLAIR}"/><circle cx="21.4" cy="22.6" r="5.5" fill="url(#or)"/>` +
  `<g fill="none" stroke="${ENCRE}" stroke-width="1.7" stroke-linecap="round" stroke-linejoin="round">${dedans}</g>`;

// La main : des doigts pleins, réunis par un seul bord clair. Le poignet est le trait soufre.
const doigt = (x, y, l, h) => {
  const r = l / 2;
  return `M${x} ${y + r} A${r} ${r} 0 0 1 ${x + l} ${y + r} L${x + l} ${y + h} L${x} ${y + h} Z`;
};
const main = (doigts, pouce, paume) => {
  const tout = [...doigts.map((d) => doigt(...d)), pouce, paume].join(' ');
  const plis = doigts.slice(1).map(([x, y]) => `M${x} ${Math.max(y + 2.4, 13)} L${x} 18.4`).join(' ');
  return `<path d="${tout}" fill="${CLAIR}" stroke="${CLAIR}" stroke-width="2.6" stroke-linejoin="round"/>` +
    `<rect x="11" y="25.2" width="10.8" height="3.6" rx="1.8" fill="${CLAIR}" stroke="${CLAIR}" stroke-width="2.2"/>` +
    `<path d="${tout}" fill="${ENCRE}"/>` +
    `<path d="${doigt(...doigts[0])}" fill="url(#lame)"/>` +
    `<path d="${plis}" fill="none" stroke="#8FA6B8" stroke-opacity="0.75" stroke-width="0.7" stroke-linecap="round"/>` +
    `<rect x="11" y="25.4" width="10.8" height="3.2" rx="1.6" fill="url(#or)"/>`;
};
const PAUME = 'M10.2 15.5 L22.8 15.5 L22.8 19.5 Q22.8 24.2 18.8 24.2 L14.4 24.2 Q12.2 24.2 11.1 22.2 Z';
const POUCE = 'M11.2 22.6 L6.9 17.6 Q5.7 16 7.1 14.9 Q8.4 14 9.7 15.4 L12 18 Z';

const loupe = (signe) =>
  trait('M20.2 20.2 L26 26', 3.2, SOUFRE) +
  `<circle cx="14" cy="14" r="8" fill="#FFFFFF" fill-opacity="0.28" stroke="${CLAIR}" stroke-width="4.4"/>` +
  `<circle cx="14" cy="14" r="8" fill="none" stroke="url(#lame)" stroke-width="2.3"/>` + trait(signe, 1.7);
const interdit =
  `<circle cx="16" cy="16" r="8.6" fill="none" stroke="${CLAIR}" stroke-width="5.4"/>` +
  trait('M10.2 10.2 L21.8 21.8', 3) + `<circle cx="16" cy="16" r="8.6" fill="none" stroke="url(#lame)" stroke-width="3"/>`;

const doux = (t) => 0.5 - 0.5 * Math.cos(Math.PI * 2 * t);
/** Le Cran s'ouvre et se referme : la pièce soufre descend le long du trait, puis remonte. */
const attente = (t) => {
  const d = 5.4 * doux(t);
  return plein(`M13 ${16 - 7.2 + d / 2.6} A7.2 7.2 0 0 0 13 ${16 + 7.2 + d / 2.6} Z`.replace(/ -/g, ' -')) +
    plein('M15.1 5.6 L16.9 5.6 L16.9 26.4 L15.1 26.4 Z') +
    plein(`M19 ${11.4 - 4 + d} A7.2 7.2 0 0 1 19 ${11.4 + 10.4 + d} Z`, 'or');
};
const IMAGES = 20;
const anime = (f) => Array.from({ length: IMAGES }, (_, i) => f(i / IMAGES));

/** Nom, [point actif], dessin ou suite d'images. */
const FORMES = {
  default: [POINTE, demi(17.6, 22.2, 4.3, -45) + lame],
  progress: [POINTE, anime((t) => demi(19.4, 23, 4.3, -45 + 360 * t) + lame)],
  wait: [[16, 16], anime(attente)],
  help: [POINTE, badge('<path d="M19.6 21 Q19.6 19.4 21.4 19.4 Q23.3 19.4 23.3 21 Q23.3 22.2 21.4 22.9"/><path d="M21.4 25.5 L21.4 25.6"/>') + lame],
  copy: [POINTE, badge('<path d="M21.4 19.8 L21.4 25.4 M18.6 22.6 L24.2 22.6"/>') + lame],
  alias: [POINTE, badge('<path d="M19 25 Q19 21.4 23.4 21.4 M21.6 19.4 L23.7 21.4 L21.6 23.4"/>') + lame],
  'context-menu': [POINTE, badge('<path d="M18.8 20.6 L24 20.6 M18.8 22.7 L24 22.7 M18.8 24.8 L22.4 24.8"/>') + lame],
  pointer: [[14, 3], main([[12.2, 3.4, 3.5, 15], [15.9, 9.6, 3.2, 9], [19.3, 10.6, 3.4, 8]], POUCE, PAUME)],
  grab: [[16, 13], main([[10.3, 6.4, 3, 12], [13.5, 4.6, 3, 14], [16.7, 5.2, 3, 13], [19.9, 7.4, 2.9, 11]], POUCE, PAUME)],
  grabbing: [[16, 15], main([[10.3, 11.6, 3, 7], [13.5, 10.8, 3, 8], [16.7, 11, 3, 8], [19.9, 12, 2.9, 7]], 'M10.4 21 L8.2 18.4 Q7.4 16.6 9 15.8 L11.6 16 Z', PAUME)],
  text: [[16, 16], trait('M12.6 6.6 Q16 6.8 16 9.4 Q16 6.8 19.4 6.6 M16 9 L16 23 M12.6 25.4 Q16 25.2 16 22.6 Q16 25.2 19.4 25.4', 1.8) + perle(16, 16, 1.3)],
  crosshair: [[16, 16], trait('M16 4.5 L16 11.6 M16 20.4 L16 27.5 M4.5 16 L11.6 16 M20.4 16 L27.5 16', 1.8) + perle(16, 16, 1.2)],
  cell: [[16, 16], plein('M14 6.5 L18 6.5 L18 14 L25.5 14 L25.5 18 L18 18 L18 25.5 L14 25.5 L14 18 L6.5 18 L6.5 14 L14 14 Z') + perle()],
  move: [[16, 16], trait('M16 9 L16 23 M9 16 L23 16', 2.2) + [0, 90, 180, 270].map((a) => tourne(a, plein('M16 3.8 L19.8 8.2 L12.2 8.2 Z'))).join('') +
    `<path d="M16 8 L16 24 M8 16 L24 16" stroke="${ENCRE}" stroke-width="2.2"/>` + perle()],
  'not-allowed': [[16, 16], interdit],
  'ns-resize': [[16, 16], double(0)],
  'ew-resize': [[16, 16], double(90)],
  'nesw-resize': [[16, 16], double(45)],
  'nwse-resize': [[16, 16], double(-45)],
  'col-resize': [[16, 16], plein('M4.4 16 L9.6 11.6 L9.6 20.4 Z') + plein('M27.6 16 L22.4 11.6 L22.4 20.4 Z') + trait('M13.6 7.5 L13.6 24.5', 2) + trait('M18.4 7.5 L18.4 24.5', 2, SOUFRE)],
  'zoom-in': [[14, 14], loupe('M14 11 L14 17 M11 14 L17 14')],
  'zoom-out': [[14, 14], loupe('M11 14 L17 14')],
};
FORMES['row-resize'] = [[16, 16], tourne(90, FORMES['col-resize'][1])];
FORMES['vertical-text'] = [[16, 16], tourne(90, FORMES.text[1])];

// Les anciens noms : X11, Qt et GTK demandent encore la même forme autrement.
const NOMS = {
  default: 'left_ptr arrow top_left_arrow center_ptr right_ptr',
  progress: 'left_ptr_watch half-busy',
  wait: 'watch',
  help: 'question_arrow whats_this left_ptr_help',
  copy: 'dnd-copy',
  alias: 'link dnd-link',
  pointer: 'hand hand1 hand2 pointing_hand',
  grab: 'openhand',
  grabbing: 'closedhand dnd-move dnd-none',
  text: 'xterm ibeam',
  crosshair: 'cross tcross color-picker',
  cell: 'plus',
  move: 'fleur all-scroll size_all all-resize',
  'not-allowed': 'no-drop forbidden crossed_circle circle dnd-no-drop',
  'ns-resize': 'n-resize s-resize sb_v_double_arrow top_side bottom_side size_ver v_double_arrow',
  'ew-resize': 'e-resize w-resize sb_h_double_arrow left_side right_side size_hor h_double_arrow',
  'nesw-resize': 'ne-resize sw-resize top_right_corner bottom_left_corner size_bdiag',
  'nwse-resize': 'nw-resize se-resize top_left_corner bottom_right_corner size_fdiag',
  'col-resize': 'split_h',
  'row-resize': 'split_v',
};

const svg = (dessin, cote) =>
  `<svg xmlns="http://www.w3.org/2000/svg" width="${cote}" height="${cote}" viewBox="0 0 32 32">${DEFS}<g filter="url(#ombre)">${dessin}</g></svg>`;

module.exports = { FORMES, NOMS, svg };

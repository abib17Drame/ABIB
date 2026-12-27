// SPDX-License-Identifier: GPL-3.0-or-later
// Dessine l'écran de démarrage : la phrase du disque et l'attente (CHI-005, ADR-065).
//
//     node outils/demarrage.js                écrit image/racine/usr/share/plymouth/themes/abib
'use strict';
const fs = require('fs');
const path = require('path');
const { chromium } = require('playwright');

const RACINE = path.join(__dirname, '..');
const lire = (f) => fs.readFileSync(path.join(RACINE, f), 'utf8');
const THEME = path.join(RACINE, 'image/racine/usr/share/plymouth/themes/abib');
// Une seule source pour les couleurs : la table des jetons, colonne « Nuit ».
const jeton = (nom) => lire('specs/03-design/jetons.md').match(new RegExp(`^\\| \`${nom}\` \\| \`#\\w+\` \\| \`(#\\w+)\``, 'm'))[1];
const mot = (langue) => lire(`textes/${langue}/demarrage.ftl`).match(/^phrase-du-disque = (.+)$/m)[1];
const police = (nom) => fs.readFileSync(path.join(RACINE, `bibliotheques/abib-widgets/polices/${nom}.ttf`)).toString('base64');

const [fond, champ, encre, encre2, trait] = ['fond', 'champ', 'encre', 'encre-2', 'trait'].map(jeton);
// Le cran, en trois morceaux : design/logo/cran-clair.svg.
const CRAN = [...lire('design/logo/cran-clair.svg').matchAll(/ d="([^"]+)"/g)].map((m) => m[1]);
const cran = (cote, forces) => `<svg width="${cote}" height="${cote}" viewBox="0 0 24 24">${CRAN.map((d, i) => `<path fill="${encre}" fill-opacity="${forces[i]}" d="${d}"/>`).join('')}</svg>`;
const signe = (l, h, corps) => `<svg width="${l}" height="${h}" viewBox="0 0 ${l} ${h}" fill="none" stroke="${encre2}" stroke-width="2" stroke-linecap="round" stroke-linejoin="round">${corps}</svg>`;

const BOITE = { l: 480, h: 300 };
const IMAGES = 48;

const dessins = {
  // Le champ se pose au centre exact de la boîte. Le titre vit donc dans sa moitié haute.
  'box.png': [BOITE.l, BOITE.h, `<div class="boite">${cran(40, [1, 1, 1])}<b>${mot('fr')}</b><span lang="en">${mot('en')}</span></div>`],
  'entry.png': [320, 44, '<div class="champ"></div>'],
  'lock.png': [1, 44, ''],
  'bullet.png': [10, 10, '<div class="point"></div>'],
  'keyboard.png': [36, 36, signe(36, 36, '<rect x="4" y="9" width="28" height="18" rx="4"/><path d="M10 15h.01M15 15h.01M21 15h.01M26 15h.01M12 21h12"/>')],
  'capslock.png': [36, 36, signe(36, 36, `<path stroke="${encre}" d="M18 6 7 17h6v7h10v-7h6zM13 30h10"/>`)],
};
// L'attente : la lumière passe d'un morceau du cran au suivant, sans à-coup.
for (let i = 0; i < IMAGES; i += 1) {
  const forces = CRAN.map((_, n) => (0.35 + 0.65 * Math.max(0, Math.cos((2 * Math.PI * i) / IMAGES - (2 * Math.PI * n) / 3))).toFixed(3));
  dessins[`throbber-${String(i + 1).padStart(4, '0')}.png`] = [64, 64, cran(64, forces)];
}

(async () => {
  const navigateur = await chromium.launch();
  const page = await navigateur.newPage();
  fs.mkdirSync(THEME, { recursive: true });
  for (const [nom, [l, h, corps]] of Object.entries(dessins)) {
    await page.setViewportSize({ width: Math.max(l, 1), height: h });
    await page.setContent(`<style>
      @font-face{font-family:Mona;font-weight:700;src:url(data:font/ttf;base64,${police('MonaSansCondensed-Bold')})}
      @font-face{font-family:Mona;font-weight:400;src:url(data:font/ttf;base64,${police('MonaSans-Regular')})}
      *{box-sizing:border-box}html,body{margin:0;background:transparent}svg{display:block}
      .boite{height:${BOITE.h}px;display:flex;flex-direction:column;align-items:center;font-family:Mona;color:${encre}}
      .boite b{font-size:26px;line-height:30px;margin-top:12px}.boite span{font-size:15px;line-height:22px;color:${encre2}}
      .champ{height:44px;border-radius:4px;background:${champ};border:1px solid ${trait}}
      .point{width:10px;height:10px;border-radius:5px;background:${encre}}
    </style>${corps}`);
    await page.evaluate(() => document.fonts.ready);
    await page.screenshot({ path: path.join(THEME, nom), omitBackground: true, clip: { x: 0, y: 0, width: l, height: h } });
  }
  await navigateur.close();
  const conf = path.join(THEME, 'abib.plymouth');
  const texte = fs.readFileSync(conf, 'utf8').replace(/^(Background\w+Color)=.*$/gm, `$1=0x${fond.slice(1)}`);
  fs.writeFileSync(conf, texte);
})();

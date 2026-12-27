// SPDX-License-Identifier: GPL-3.0-or-later
// Écrit le thème de curseurs ABIB au format Xcursor, depuis design/curseurs/formes.js (ADR-045).
//
//     node outils/curseurs.js                 écrit image/racine/usr/share/icons/ABIB
//     node outils/curseurs.js planche.png     une planche à regarder
'use strict';
const fs = require('fs');
const path = require('path');
const { chromium } = require('playwright');
const { FORMES, NOMS, svg } = require('../design/curseurs/formes.js');

const THEME = path.join(__dirname, '../image/racine/usr/share/icons/ABIB');
// Une taille nette par échelle d'écran : 100, 125, 150, 200, 250 et 300 %.
const TAILLES = [24, 30, 36, 48, 60, 72];
const COTE = 4 / 3;
const DUREE = 50;

/** Xcursor : un en-tête, une table, puis chaque image en BGRA prémultiplié. */
function xcursor(images) {
  const table = 16 + images.length * 12;
  const tete = Buffer.alloc(table);
  tete.write('Xcur', 0, 'latin1');
  [16, 0x10000, images.length].forEach((v, i) => tete.writeUInt32LE(v, 4 + i * 4));
  let ou = table;
  const corps = images.map(({ taille, cote, x, y, duree, pixels }, i) => {
    [0xfffd0002, taille, ou].forEach((v, n) => tete.writeUInt32LE(v, 16 + i * 12 + n * 4));
    const image = Buffer.alloc(36 + pixels.length);
    [36, 0xfffd0002, taille, 1, cote, cote, x, y, duree].forEach((v, n) => image.writeUInt32LE(v, n * 4));
    for (let p = 0; p < pixels.length; p += 4) {
      const a = pixels[p + 3];
      for (const [de, vers] of [[2, 0], [1, 1], [0, 2]]) image[36 + p + vers] = Math.round((pixels[p + de] * a) / 255);
      image[36 + p + 3] = a;
    }
    ou += image.length;
    return image;
  });
  return Buffer.concat([tete, ...corps]);
}

async function planche(page, sortie) {
  const cases = Object.entries(FORMES).map(([nom, [, d]]) => `<div>${svg(Array.isArray(d) ? d[7] : d, 96)}<br>${svg(Array.isArray(d) ? d[7] : d, 32)}</div>`).join('');
  const fonds = ['#F6F9FA', '#0A1217', '#FFC800'];
  await page.setViewportSize({ width: 1200, height: 1260 });
  await page.setContent(`<style>body{margin:0}section{display:grid;grid-template-columns:repeat(10,1fr);padding:8px;text-align:center}</style>${fonds.map((f) => `<section style="background:${f}">${cases}</section>`).join('')}`);
  await page.screenshot({ path: sortie });
}

(async () => {
  const navigateur = await chromium.launch();
  const page = await navigateur.newPage();
  if (process.argv[2]) {
    await planche(page, process.argv[2]);
    return navigateur.close();
  }
  const dossier = path.join(THEME, 'cursors');
  fs.mkdirSync(dossier, { recursive: true });
  for (const [nom, [[x, y], dessin]] of Object.entries(FORMES)) {
    const suite = Array.isArray(dessin) ? dessin : [dessin];
    const images = [];
    for (const taille of TAILLES) {
      const cote = Math.round(taille * COTE);
      const lus = await page.evaluate(async ([sources, c]) => Promise.all(sources.map(async (source) => {
        const image = new Image();
        image.src = `data:image/svg+xml,${encodeURIComponent(source)}`;
        await image.decode();
        const toile = new OffscreenCanvas(c, c).getContext('2d');
        toile.drawImage(image, 0, 0, c, c);
        return btoa(Array.from(toile.getImageData(0, 0, c, c).data, (o) => String.fromCharCode(o)).join(''));
      })), [suite.map((d) => svg(d, cote)), cote]);
      const point = (v) => Math.min(cote - 1, Math.round((v / 32) * cote));
      for (const lu of lus) {
        images.push({ taille, cote, x: point(x), y: point(y), duree: suite.length > 1 ? DUREE : 0, pixels: Buffer.from(lu, 'base64') });
      }
    }
    fs.writeFileSync(path.join(dossier, nom), xcursor(images));
    for (const ancien of (NOMS[nom] || '').split(' ').filter(Boolean)) {
      const lien = path.join(dossier, ancien);
      fs.rmSync(lien, { force: true });
      fs.symlinkSync(nom, lien);
    }
  }
  await navigateur.close();
})();

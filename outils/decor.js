// SPDX-License-Identifier: GPL-3.0-or-later
// Tire du prototype les images du Cran en relief : fonds d'écran et décor des fenêtres (ADR-016, ADR-024).
//
//     node outils/decor.js dossier    puis convertir les PNG en JPEG
'use strict';
const fs = require('fs');
const path = require('path');
const { chromium } = require('playwright');

const HEURES = { aube: 0, jour: 0.36, soir: 0.68, nuit: 1 };
const VUES = {
  fond: { accent: 1, taille: [2560, 1440], centre: [0.34, -0.1], zoom: 1.25 },
  decor: { accent: 0, taille: [2400, 1000], centre: [0.62, 0.02], zoom: 1.75 },
};

(async () => {
  const sortie = process.argv[2];
  const source = fs.readFileSync(path.join(__dirname, '../design/prototype/fond.js'), 'utf8');
  const navigateur = await chromium.launch({ args: ['--use-angle=swiftshader', '--enable-unsafe-swiftshader'] });
  const page = await navigateur.newPage();
  await page.setContent('<canvas id="c"></canvas>');
  await page.addScriptTag({ content: `${source}; window.Fond = Fond;` });
  for (const [vue, { accent, taille, centre, zoom }] of Object.entries(VUES)) {
    for (const [nom, heure] of Object.entries(HEURES)) {
      const image = await page.evaluate(([[l, h], v]) => {
        const toile = document.getElementById('c');
        if (!Fond.actif) Fond.ouvrir(toile);
        Fond.taille(l, h, 1);
        Fond.dessiner({ ...v, expo: 1, tilt: [0.2, -0.12], g: [0, 0, 0], b: [0, 0, 0], d: [0, 0, 0] });
        return toile.toDataURL('image/png');
      }, [taille, { accent, centre, zoom, heure }]);
      fs.writeFileSync(path.join(sortie, `${vue}-${nom}.png`), Buffer.from(image.split(',')[1], 'base64'));
    }
  }
  await navigateur.close();
})();

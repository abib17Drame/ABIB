// SPDX-License-Identifier: MPL-2.0
// Épreuve du prototype : vraie souris, vrai clavier, puis mesures. Lancer « node epreuve.js » (Playwright requis).
'use strict';
const http = require('http'), fs = require('fs'), path = require('path'), { chromium } = require('playwright');
const TYPES = { '.html': 'text/html', '.js': 'text/javascript', '.css': 'text/css', '.woff2': 'font/woff2' };
const serveur = http.createServer((q, r) => { const f = path.join(__dirname, path.basename(new URL(q.url, 'http://x').pathname) || 'index.html'); fs.readFile(f, (e, d) => { r.writeHead(e ? 404 : 200, { 'content-type': TYPES[path.extname(f)] ?? 'text/plain' }); r.end(d); }); });
let ko = 0;
const EPREUVES = {
  'réduire, rappeler, agrandir, fermer à la souris': async (p, v) => {
    await p.click('[data-app=photos]'); await p.waitForTimeout(700); await p.click('.fenetre:not([hidden]) .reduire'); await p.waitForTimeout(700);
    await v('réduite', () => W.photos.reduite && W.photos.e.hidden); await p.click('[data-app=photos]'); await p.waitForTimeout(700); await v('revenue', () => W.photos.ouverte && active === W.photos);
    await p.click('.fenetre:not([hidden]) .agrandir'); await p.waitForTimeout(700); await v('agrandie', () => Math.abs(W.photos.l.cible - (L - 24)) < 1); await p.click('.fenetre:not([hidden]) .fermer'); await p.waitForTimeout(700); await v('fermée', () => !W.photos.ouverte && !W.photos.reduite && W.photos.e.hidden);
  },
  'redimensionner par un coin': async (p, v) => {
    await p.click('[data-app=web]'); await p.waitForTimeout(700); const b = await p.locator('.fenetre:not([hidden]) .b-se').boundingBox(), l = await p.evaluate(() => W.web.l.valeur);
    await p.mouse.move(b.x + 9, b.y + 9); await p.mouse.down(); await p.mouse.move(b.x + 109, b.y + 49, { steps: 5 }); await p.mouse.up(); await p.waitForTimeout(200); await v('plus large', l => W.web.l.valeur > l + 60, l);
  },
  'ranger au clavier, choisir la voisine': async (p, v) => {
    await p.click('[data-app=photos]'); await p.waitForTimeout(500); await p.click('[data-app=fichiers]'); await p.waitForTimeout(500); await p.keyboard.press('Control+ArrowLeft'); await p.waitForTimeout(500);
    await v('la voisine est proposée', () => !Voisin.e.hidden); await p.keyboard.press('Enter'); await p.waitForTimeout(700); await v('deux moitiés', () => W.fichiers.rangee === 'gauche' && W.photos.rangee === 'droite');
    await p.keyboard.press('Control+ArrowUp'); await p.waitForTimeout(300); await v('quart', () => W.photos.rangee === 'hd');
  },
  'plein écran, la Barre s\'efface et revient': async (p, v) => {
    await p.click('[data-app=photos]'); await p.waitForTimeout(500); await p.keyboard.press('F11'); await p.waitForTimeout(900); await v('Barre sortie', () => B.y.valeur > 90 && W.photos.h.valeur > H - 1);
    const s = await p.locator('#cadre').boundingBox(); await p.mouse.move(400, s.y + s.height - 2); await p.waitForTimeout(700); await v('Barre revenue', () => B.y.valeur < 5); await p.keyboard.press('Escape'); await p.waitForTimeout(500); await v('sortie', () => W.photos.rangee === '');
  },
  'vue d\'ensemble et Espaces': async (p, v) => {
    await p.click('[data-app=photos]'); await p.waitForTimeout(400); await p.click('[data-app=web]'); await p.waitForTimeout(400); await p.keyboard.press('Control+Tab'); await p.waitForTimeout(600); await v('ensemble', () => ensemble && !Ensemble.e.hidden);
    await p.keyboard.type('phot'); await p.keyboard.press('Enter'); await p.waitForTimeout(500); await v('filtrée au clavier', () => !ensemble && active === W.photos); await p.keyboard.press('Control+PageDown'); await p.waitForTimeout(500); await v('nouvel Espace vide', () => Espaces.i === 1 && !visibles().length);
    await p.keyboard.press('Control+PageUp'); await p.waitForTimeout(1300); await v('l\'Espace vide disparaît', () => Espaces.i === 0 && Espaces.noms.length === 1 && visibles().length === 2);
  },
  'menus au clic droit et au clavier': async (p, v) => {
    await p.click('[data-app=fichiers]', { button: 'right' }); await p.waitForTimeout(300); await v('menu ouvert', () => Menu.ouvert); await p.keyboard.press('ArrowDown'); await p.keyboard.press('Escape'); await p.waitForTimeout(500); await v('menu fermé', () => Menu.e.hidden);
    await p.mouse.click(300, 90, { button: 'right' }); await p.waitForTimeout(300); await v('menu du bureau', () => Menu.ouvert);
  },
  'fichiers : créer, renommer, jeter, annuler': async (p, v) => {
    await p.click('[data-app=fichiers]'); await p.waitForTimeout(700); await p.click('.chemin .petit'); await p.waitForTimeout(200); await p.keyboard.type('Entretiens'); await p.keyboard.press('Enter'); await p.waitForTimeout(400); await v('créé', () => FS.dossier('Documents').enfants.some(o => o.nom === 'Entretiens'));
    await p.locator('.objet', { hasText: 'Entretiens' }).click(); await p.keyboard.press('Delete'); await p.waitForTimeout(500); await v('jeté', () => FS.corbeille.enfants.length === 1); await p.locator('.bulle .petit', { hasText: 'Annuler' }).last().click(); await p.waitForTimeout(400); await v('revenu', () => !FS.corbeille.enfants.length && FS.dossier('Documents').enfants.some(o => o.nom === 'Entretiens'));
    const a = await p.locator('.objet', { hasText: 'Budget' }).boundingBox(), b = await p.locator('.cote button', { hasText: 'Bureau' }).boundingBox(); await p.mouse.move(a.x + 60, a.y + 50); await p.mouse.down(); await p.mouse.move(b.x + 40, b.y + 15, { steps: 6 }); await p.mouse.up(); await p.waitForTimeout(400); await v('glissé vers Bureau', () => FS.dossier('Bureau').enfants[0]?.nom === 'Budget 2027');
  },
  'recherche : réglage changé depuis la liste, calcul, nom d\'ailleurs': async (p, v) => {
    await p.keyboard.press('Control+k'); await p.waitForTimeout(500); await p.keyboard.type('lumière 40'); await p.waitForTimeout(150); await p.keyboard.press('Enter'); await p.waitForTimeout(300); await v('lumière à 40', () => Reglage.lumiere.v === 40);
    const premier = async q => { await p.fill('#requete', ''); await p.keyboard.type(q); await p.waitForTimeout(120); return p.evaluate(() => R.items[0]?.nom); };
    await p.evaluate(() => B.aller('recherche')); await p.waitForTimeout(400); for (const [q, r] of [['12*(3+4)', '84'], ['panneau de configuration', 'Tous les réglages'], ['ordinateur lent', 'Pourquoi mon ordinateur est lent ?']]) { const n = await premier(q); if (n?.replace(/\u00a0/g, ' ') !== r) { ko++; console.log(`  KO « ${q} » donne « ${n} »`); } }
  },
  'échéance, avis, silence': async (p, v) => {
    await p.evaluate(() => Echeances.poser('silence', true, Date.now() + 600)); await v('silence posé', () => Reglage.silence.v); await p.evaluate(() => Avis.envoyer({ app: 'web', titre: 'Muet' })); await v('aucune bulle', () => !Avis.bulles.length); await p.waitForTimeout(900); await v('silence levé seul', () => !Reglage.silence.v && !Echeances.l.size);
    await p.keyboard.press('Control+n'); await p.waitForTimeout(500); await v('volet des avis', () => B.mode === 'avis' && document.querySelector('.recus .rang')); await p.keyboard.press('Escape'); await v('refermé', () => B.mode === 'apps');
  },
  'tout couper, capture, filmer': async (p, v) => {
    await p.keyboard.press('Control+Escape'); await v('tout coupé', () => !Reglage.wifi.v && !Reglage.micro.v && !Reglage.camera.v); await p.keyboard.press('Control+Escape'); await v('tout rétabli', () => Reglage.wifi.v && Reglage.micro.v);
    await p.evaluate(() => B.aller('capture')); await p.waitForTimeout(500); await p.keyboard.press('Enter'); await p.waitForTimeout(500); await v('capture rangée', () => FS.dossier('Images').enfants.at(-1).toile); await p.evaluate(() => { Capture.type = 'video'; Capture.prendre(); }); await p.waitForTimeout(300); await v('on voit qu\'il filme', () => document.querySelector('.etat .point')); await p.click('.etat[data-e=film]'); await v('arrêté', () => !Capture.film);
  },
  'écrire, puis revenir dans le Fil': async (p, v) => {
    await p.click('[data-app=ecrire]'); await p.waitForTimeout(800); await p.locator('.page .bloc').nth(1).click(); await p.keyboard.type('Bonjour. '); await p.waitForTimeout(1700); await v('un moment de plus', () => F.temps.at(-1).etat.startsWith('e')); await p.evaluate(() => document.activeElement.blur()); await p.keyboard.press('Control+z'); await p.waitForTimeout(700); await v('Fil ouvert', () => B.mode === 'fil');
  },
  'boutique : installer, ouvrir, retirer': async (p, v) => {
    await p.evaluate(() => activerApp('boutique')); await p.waitForTimeout(700); await p.locator('[data-id=echecs] .petit').click(); await p.waitForTimeout(4500); await v('installé', () => APPLIS.echecs); await p.locator('[data-id=echecs] .plein').click(); await p.waitForTimeout(500); await v('ouvert', () => active?.app === 'echecs'); await p.evaluate(() => active.fermer()); await p.waitForTimeout(600); await p.locator('[data-id=echecs] .discret').click(); await v('retiré', () => !APPLIS.echecs);
  },
  'extinction puis redémarrage': async (p, v) => { await p.evaluate(() => { activerApp('photos'); B.aller('arret'); }); await p.waitForTimeout(500); await p.click('.redemarrer'); await p.waitForTimeout(4500); await v('au verrou', () => B.mode === 'verrou' && !V.ouvert && !visibles().length); },
  'trente fenêtres': async (p, v) => { await p.evaluate(() => { for (let i = 0; i < 30; i++) ouvrirTexte({ nom: `Note ${i}`, contenu: 'Texte' }); }); await p.waitForTimeout(1200); await v('la Barre tient', () => B.l.valeur <= L - 20 && visibles().length === 30); await p.evaluate(() => vue(true)); await p.waitForTimeout(1000); await v('toutes dans l\'écran', () => visibles().every(f => { const r = f.e.getBoundingClientRect(); return r.left >= -1 && r.right <= innerWidth + 1; })); },
  'anglais complet, sans mot français': async (p, v) => { await p.evaluate(() => regler('langue', 'en')); for (const m of ['reglages', 'sort', 'carte', 'reseaux', 'arret', 'capture', 'avis', 'echeances']) { await p.evaluate(m => B.aller(m), m); await p.waitForTimeout(80); await v(`volet ${m}`, m => !/[éèàùç]|\b(le|la|les|des|une|avec|réseau|Couper)\b/.test(document.querySelector(`#v-${m}`).innerText.replace('Bibliothèque', '').replace('UCAD', '')), m); } await p.evaluate(() => ouvrirReglages('ecran')); for (const [r] of await p.evaluate(() => RUBRIQUES)) { await p.evaluate(r => W.reglage.outil.aller(r), r); await v(`rubrique ${r}`, () => !/[éèàùç]|\b(le|la|les|des|une|avec)\b/.test(document.querySelector('.panneau').innerText)); } },
};
async function page(nav, o = {}) { const p = await nav.newPage({ viewport: { width: 1366, height: 818 }, ...o }); p.setDefaultTimeout(4000); const erreurs = []; p.on('pageerror', e => erreurs.push(e.message)); await p.goto(`http://127.0.0.1:${serveur.address().port}/?q=0.25`); await p.waitForFunction(() => window.ABIB && B.mode === 'verrou'); await p.waitForTimeout(1500); await p.keyboard.type('dakar'); await p.keyboard.press('Enter'); await p.waitForFunction(() => V.ouvert && B.mode === 'apps'); await p.waitForTimeout(900); return { p, erreurs }; }
async function mesurer(nav) {
  const { p } = await page(nav), r = await p.evaluate(async () => {
    const w = ms => new Promise(f => setTimeout(f, ms)), dessiner = Fond.dessiner; Fond.dessiner = () => {}; // le décor se mesure sur une vraie carte graphique
    for (const a of ['photos', 'ecrire', 'musique', 'web', 'fichiers']) { activerApp(a); await w(200); } await w(1500);
    const releve = async (action, ms) => { const t = [], brut = Boucle.pas ?? null; const fin = performance.now() + ms; action(); await new Promise(f => { const o = () => { const d = performance.now(); setTimeout(() => t.push(performance.now() - d), 0); performance.now() < fin ? requestAnimationFrame(o) : f(); }; requestAnimationFrame(o); }); t.sort((a, b) => a - b); return { images: t.length, mediane: +t[t.length >> 1].toFixed(2), p95: +t[Math.floor(t.length * 0.95)].toFixed(2) }; };
    const res = { 'vue d\'ensemble, 5 fenêtres': await releve(() => vue(true), 900) }; vue(false); await w(900); res['agrandir'] = await releve(() => active.ranger('plein'), 700); res['réglages rapides'] = await releve(() => B.aller('reglages'), 700); B.aller('apps'); await w(2500);
    let n = 0; const o = [...Boucle.rendus][0], compte = () => { n++; }; Boucle.rendus.add(compte); W.musique.outil.jouer(false); await w(1500); n = 0; await w(1500); res['images calculées au repos en 1,5 s'] = n; Boucle.rendus.delete(compte); Fond.dessiner = dessiner; return res;
  }); await p.close(); return r;
}
(async () => {
  await new Promise(r => serveur.listen(0, '127.0.0.1', r)); const nav = await chromium.launch(), filtre = process.argv[2];
  const liste = Object.entries(EPREUVES).filter(([n]) => !filtre || n.includes(filtre)); let i = 0;
  await Promise.all([1, 2, 3, 4].map(async () => { while (i < liste.length) { const [nom, f] = liste[i++], { p, erreurs } = await page(nav), manque = []; try { await f(p, async (quoi, test, arg) => { if (!await p.evaluate(test, arg)) manque.push(quoi); }); } catch (e) { manque.push(e.message.split('\n').slice(0, 3).join(' ')); } manque.push(...erreurs); if (manque.length) ko++; console.log(manque.length ? `KO  ${nom} : ${manque.join(' ; ')}` : `ok  ${nom}`); await p.close(); } }));
  if (!filtre) console.log(JSON.stringify(await mesurer(nav), null, 1)); await nav.close(); serveur.close(); console.log(ko ? `${ko} échec(s)` : 'tout passe'); process.exit(ko ? 1 : 0);
})();

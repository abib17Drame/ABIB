// SPDX-License-Identifier: MPL-2.0
'use strict';
{
const $ = s => document.querySelector(s);
const creer = (balise, classe = '', html = '') => { const e = document.createElement(balise); e.className = classe; e.innerHTML = html; return e; };
const borner = (v, a = 0, b = 1) => Math.min(b, Math.max(a, v));
const melange = (a, b, p) => a + (b - a) * p;
const lisse = (a, b, x) => { const p = borner((x - a) / (b - a)); return p * p * (3 - 2 * p); };
const attendre = ms => new Promise(r => setTimeout(r, ms * Boucle.ralenti));
const M = (v, r = 'souple', s = 0.1) => new Mobile(v, r, s);

// --- Textes ------------------------------------------------------------------------------------
const TEXTES = {
  fr: { ecrire: 'Mémoire', photos: 'Photos', musique: 'Musique', web: 'Web', fichiers: 'Fichiers', invite: 'Awa, tape ton mot de passe', refus: 'Ce n\'est pas le bon. Essaie encore', chercher: 'Que cherches-tu ?',
    lumiere: 'Lumière', son: 'Son', soleil: 'Heure du bureau', wifi: 'Wi-Fi<br>UCAD', silence: 'Silence<br>fin 18:00', mouvement: 'Moins de<br>mouvement', app: 'Application', fichier: 'Document', reglage: 'Réglage', nuit: 'Passer à la nuit', jour: 'Passer au jour',
    webq: q => `Chercher « ${q} » sur le web`, sort: 'sort de l\'ordinateur', devient: (a, b) => `${a} % → ${b} %`, deposer: 'Envoyer l\'affiche', parti: 'Affiche envoyée', coupe: 'Envoi coupé', poids: 'Affiche A3, 3,4 Mo', ko: v => v < 1000 ? `${v} Ko` : `${(v / 1000).toFixed(1).replace('.', ',')} Mo`, couper: 'Couper',
    maintenant: 'Maintenant', hier: 'hier 18:40', acote: 'Ouvrir à côté', n47: '47 pages', n52: '52 pages, avec le chapitre 3', n47b: '47 pages, début du chapitre 2', n44: '44 pages', perdu: '47 pages, le chapitre 3 vient de disparaître', trou: 'arrêt',
    visite: 'Voir la démo', arret: 'Arrêter', rsoleil: 'Déplacer le soleil', lent: 'Ralenti', reduits: 'Moins de mouvement', note: 'Prototype. Clique, tire, lance, tape.', fermer: 'Fermer', piste: 'Corniche, 6 h', artiste: 'Morceau d\'exemple' },
  en: { ecrire: 'Thesis', photos: 'Photos', musique: 'Music', web: 'Web', fichiers: 'Files', invite: 'Awa, type your password', refus: 'Not that one. Try again', chercher: 'What are you looking for?',
    lumiere: 'Brightness', son: 'Sound', soleil: 'Desktop time', wifi: 'Wi-Fi<br>UCAD', silence: 'Quiet<br>ends 18:00', mouvement: 'Less<br>motion', app: 'Application', fichier: 'Document', reglage: 'Setting', nuit: 'Switch to night', jour: 'Switch to day',
    webq: q => `Search the web for “${q}”`, sort: 'leaves the computer', devient: (a, b) => `${a}% → ${b}%`, deposer: 'Send the poster', parti: 'Poster sent', coupe: 'Sending cut', poids: 'A3 poster, 3.4 MB', ko: v => v < 1000 ? `${v} KB` : `${(v / 1000).toFixed(1)} MB`, couper: 'Cut',
    maintenant: 'Now', hier: 'yesterday 18:40', acote: 'Open alongside', n47: '47 pages', n52: '52 pages, with chapter 3', n47b: '47 pages, early chapter 2', n44: '44 pages', perdu: '47 pages, chapter 3 has just vanished', trou: 'off',
    visite: 'Watch the demo', arret: 'Stop', rsoleil: 'Move the sun', lent: 'Slow motion', reduits: 'Less motion', note: 'Prototype. Click, drag, throw, type.', fermer: 'Close', piste: 'Corniche, 6 am', artiste: 'Sample track' },
};
let langue = 'fr';
const t = (c, ...a) => { const v = TEXTES[langue][c]; return typeof v === 'function' ? v(...a) : v; };

// --- Icônes d'applications : une pièce tient, une pièce bouge -------------------------------------
let ident = 0;
function tuile(nom) {
  const D = {
    ecrire: ['#FF8A66', '#E8482F', '<path d="M12 9h9v9h9v13H12z" fill="#fff"/><path d="M23 9a7 7 0 0 1 7 7h-7z" fill="#5A130A"/>'],
    photos: ['#2FD3B5', '#0A8C86', '<path d="M7 31a10 10 0 0 1 20 0z" fill="#fff"/><path d="M20 31a7.500 7.500 0 0 1 15 0z" fill="#07494F"/><circle cx="28" cy="14" r="4.500" fill="#FFC800"/>'],
    musique: ['#FF6E9C', '#C81F5C', '<rect x="10" y="17" width="5" height="14" rx="2.500" fill="#fff"/><rect x="18.500" y="9" width="5" height="22" rx="2.500" fill="#fff"/><path d="M27 13a8.500 8.500 0 0 1 0 17z" fill="#560622"/>'],
    web: ['#7BD65A', '#2B8C3C', '<path d="M18 9a12 12 0 0 0 0 24z" fill="#fff"/><path d="M24 9a12 12 0 0 1 0 24z" fill="#0C3E1B"/><rect x="19.300" y="9" width="3.400" height="24" fill="#fff"/>'],
    fichiers: ['#9AB4C4', '#526E80', '<path d="M8 17h26v11a4 4 0 0 1-4 4H12a4 4 0 0 1-4-4z" fill="#fff"/><path d="M8 14.500V11h9a5 5 0 0 1 5 3.500z" fill="#162833"/>'],
    reglage: ['#4A5C68', '#1F2C36', '<rect x="9" y="13" width="24" height="4" rx="2" fill="#fff"/><rect x="9" y="25" width="24" height="4" rx="2" fill="#fff"/><circle cx="26" cy="15" r="5" fill="#FFC800"/><circle cx="16" cy="27" r="5" fill="#fff"/>'],
    sort: ['#5C9AFF', '#1F68F0', '<path d="M11 24v7h20v-7" fill="none" stroke="#fff" stroke-width="4" stroke-linecap="round"/><path d="M21 25V11m-6 6l6-6 6 6" fill="none" stroke="#fff" stroke-width="4" stroke-linecap="round" stroke-linejoin="round"/>'],
  }[nom], id = `t${ident++}`;
  return `<svg class="tuile" viewBox="0 0 42 42" aria-hidden="true"><defs><linearGradient id="${id}" x2="0" y2="1"><stop stop-color="${D[0]}"/><stop offset="1" stop-color="${D[1]}"/></linearGradient></defs><path d="M21 0C36 0 42 6 42 21S36 42 21 42 0 36 0 21 6 0 21 0z" fill="url(#${id})"/><path d="M21 .8C35.500.8 41.200 6.500 41.200 21S35.500 41.200 21 41.200.8 35.500.8 21 6.500.8 21 .8z" fill="none" stroke="#fff" stroke-opacity=".28" stroke-width="1.200"/>${D[2]}</svg>`;
}

// --- Paysages calculés -----------------------------------------------------------------------------
function paysage(canvas, graine, l = 720, h = 480) {
  const PALETTES = [['#FF9E6B', '#FFD9A0', '#C4445A', '#3B1238'], ['#7FD6E0', '#E8F6E6', '#1C8C9C', '#0A3A4C'], ['#F4C9B0', '#FBE9D2', '#D98A5B', '#7A3B22'], ['#0E2A47', '#3B6E8F', '#12304A', '#050D18'], ['#FFC2B8', '#FFE7DA', '#E8778A', '#7C2B4E'], ['#B9DC9C', '#F4F3C4', '#4C9A5A', '#123F2C']];
  canvas.width = l; canvas.height = h;
  const x = canvas.getContext('2d'), [ciel, bas, loin, pres] = PALETTES[graine % 6], g = x.createLinearGradient(0, 0, 0, h * 0.8);
  g.addColorStop(0, ciel); g.addColorStop(1, bas); x.fillStyle = g; x.fillRect(0, 0, l, h);
  const sx = l * (0.28 + (graine * 0.37) % 0.5), sy = h * (0.26 + (graine * 0.13) % 0.2), r = h * (graine === 3 ? 0.07 : 0.12), lueur = x.createRadialGradient(sx, sy, r * 0.5, sx, sy, r * 5);
  lueur.addColorStop(0, '#FFF3C8B0'); lueur.addColorStop(1, '#FFF3C800'); x.fillStyle = lueur; x.fillRect(0, 0, l, h);
  x.fillStyle = graine === 3 ? '#F4F0DC' : '#FFF6DA'; x.beginPath(); x.arc(sx, sy, r, 0, 7); x.fill();
  const hex = c => [1, 3, 5].map(i => parseInt(c.slice(i, i + 2), 16)), a = hex(bas), b = hex(loin), c = hex(pres);
  for (let k = 0; k < 6; k++) {
    const p = k / 5, q = p < 0.5 ? a.map((v, i) => melange(melange(v, b[i], 0.45), b[i], p * 2)) : b.map((v, i) => melange(v, c[i], p * 2 - 1));
    x.fillStyle = `rgb(${q.map(Math.round)})`; x.beginPath(); x.moveTo(0, h);
    for (let i = 0; i <= l; i += 4) { const u = i / l * (2.2 + graine % 3) + graine * 7.3 + k * 2.1; x.lineTo(i, h * (0.52 + p * 0.36) - h * (0.10 - p * 0.03) * (Math.sin(u) * 0.6 + Math.sin(u * 2.3 + k) * 0.3 + Math.sin(u * 5.1 + graine) * 0.08)); }
    x.lineTo(l, h); x.fill();
  }
}

// --- Scène --------------------------------------------------------------------------------------------
const scene = $('#scene'), cadre = $('#cadre'), QUALITE = +new URLSearchParams(location.search).get('q') || 0;
let L = 1366, H = 768, echelle = 1, portrait = false;
function mesurer() {
  const { width: w, height: h } = cadre.getBoundingClientRect();
  portrait = h > w * 0.95; echelle = portrait ? w / 620 : Math.min(w / 1366, h / 768);
  L = Math.round(w / echelle); H = Math.round(h / echelle);
  scene.style.cssText = `width:${L}px;height:${H}px;transform:scale(${echelle})`;
  nettete(true);
}
let fine = true;
function nettete(oui) { fine = oui; const d = Math.min(devicePixelRatio || 1, 1.5) * echelle; Fond.taille(L, H, QUALITE || (oui ? Math.max(d, 1.5) : d * 0.7)); }
const point = e => { const r = scene.getBoundingClientRect(); return { x: (e.clientX - r.left) / echelle, y: (e.clientY - r.top) / echelle }; };
function geste(cible, debut) { // un seul chemin pour la souris et le doigt
  cible.addEventListener('pointerdown', e => {
    const q = point(e), g = debut(q, e); if (!g) return;
    e.stopPropagation(); try { cible.setPointerCapture(e.pointerId); } catch { /* pointeur simulé */ }
    const bouge = ev => g.bouge?.(point(ev), ev.timeStamp), fin = ev => { cible.removeEventListener('pointermove', bouge); cible.removeEventListener('pointerup', fin); cible.removeEventListener('pointercancel', fin); g.fin?.(point(ev)); };
    cible.addEventListener('pointermove', bouge); cible.addEventListener('pointerup', fin); cible.addEventListener('pointercancel', fin);
  });
}

// --- Décor et lumière -----------------------------------------------------------------------------------
const D = { heure: M(1 / 3, 'ample', 0.0004), expo: M(0, 'ample', 0.001), zoom: M(1, 'ample', 0.0005), cx: M(0, 'ample', 0.0005), cy: M(0, 'ample', 0.0005), tx: M(0.2, 'ample', 0.0005), ty: M(-0.12, 'ample', 0.0005),
  g: [M(-3, 'vif', 0.001), M(0.4, 'vif', 0.001), M(0, 'vif', 0.001)], b: [M(0, 'vif', 0.001), M(3, 'vif', 0.001), M(0, 'vif', 0.001)], d: [M(3, 'vif', 0.001), M(-0.4, 'vif', 0.001), M(0, 'vif', 0.001)] };
const THEME = { '--plan': ['#F6F9FA', '#16212A'], '--plan-2': ['#E7EEF0', '#22303B'], '--champ': ['#FFFFFF', '#101A22'], '--encre': ['#0C1820', '#F0F5F7'], '--encre-2': ['#4C5D67', '#A9BAC5'], '--filet': ['#0C182018', '#FFFFFF1C'], '--bord': ['#FFFFFFB0', '#FFFFFF26'] };
const canaux = c => [1, 3, 5, 7].map(i => c.length > i ? parseInt(c.slice(i, i + 2), 16) : 255);
let themeAvant = -1;
function dessinerDecor() {
  const calme = [D.heure, D.expo, D.zoom, D.cx, D.cy, D.tx, D.ty, ...D.g, ...D.b, ...D.d].every(m => m.auRepos()); if (calme !== fine) nettete(calme); // net au repos, léger en mouvement
  const v = m => m.map(x => x.valeur), clair = L / H / 1.78;
  Fond.dessiner({ centre: [D.cx.valeur * (portrait ? 0 : clair), D.cy.valeur + (portrait ? 0.1 : 0)], tilt: [D.tx.valeur, D.ty.valeur], zoom: D.zoom.valeur * (portrait ? 0.42 : 1), heure: borner(D.heure.valeur), expo: Math.max(0, D.expo.valeur), g: v(D.g), b: v(D.b), d: v(D.d) });
  const n = Math.round(lisse(0.5, 0.7, D.heure.valeur) * 40) / 40;
  if (n !== themeAvant) { themeAvant = n; for (const [k, [a, b]] of Object.entries(THEME)) { const x = canaux(a), y = canaux(b), r = x.map((c, i) => melange(c, y[i], n)); document.documentElement.style.setProperty(k, `rgb(${r.slice(0, 3).map(Math.round).join(' ')} / ${r[3] / 255})`); } }
}
function pencher(x, y) { if (Boucle.reduits) return; D.tx.viser(0.2 - (x / L - 0.5) * 0.10); D.ty.viser(-0.12 + (y / H - 0.5) * 0.07); }
function cadrer(mode) {
  const [z, x, y] = { eteint: [0.62, 0, 0], verrou: [1.16, 0.80, 0.02], bureau: [1.62, 0.42, -0.02], recul: [1.34, 0.42, 0] }[mode];
  D.zoom.viser(z); D.cx.viser(x); D.cy.viser(y);
}
const rassembler = () => { for (const p of [D.g, D.b, D.d]) for (const m of p) m.viser(0); };
function frapper(force = 1) { D.g[2].vitesse += 1.4 * force; D.b[2].vitesse -= 1.0 * force; D.d[2].vitesse += 2.2 * force; for (const p of [D.g, D.b, D.d]) p[2].viser(0); }

// --- Horloge du verrou --------------------------------------------------------------------------------------
const C = { chiffres: [], y: M(1, 'souple', 0.002), texte: '' };
function heureEcrite() {
  const d = new Date(), l = langue === 'fr' ? 'fr-FR' : 'en-GB', h = d.toLocaleTimeString(l, { hour: '2-digit', minute: '2-digit' });
  if (h !== C.texte) {
    C.texte = h; const e = $('#horloge .h'); e.replaceChildren(...[...h].map(c => creer('span', '', c)));
    C.chiffres = [...h].map((_, i) => C.chiffres[i] ?? M(1, 'vif', 0.002)); const he = $('#etats .heure'); if (he) he.textContent = h;
  }
  $('#horloge .d').textContent = d.toLocaleDateString(l, { weekday: 'long', day: 'numeric', month: 'long' });
}
function montrerHorloge(oui) { C.chiffres.forEach((m, i) => m.viser(oui ? 0 : 1, { retard: i * 0.035, ressort: oui ? 'vif' : 'souple' })); C.y.viser(oui ? 0 : 1); }
function dessinerHorloge() {
  const e = $('#horloge'), k = portrait ? 0.86 : 1; e.style.transform = `translate(${portrait ? 40 : 76}px,${portrait ? 96 : 64}px) scale(${k})`;
  e.style.color = `rgb(${melange(12, 255, lisse(0.36, 0.5, D.heure.valeur) || lisse(0.2, 0, D.heure.valeur) * 0)} ${melange(24, 255, lisse(0.36, 0.5, D.heure.valeur))} ${melange(32, 255, lisse(0.36, 0.5, D.heure.valeur))})`;
  C.chiffres.forEach((m, i) => { const s = e.lastChild.children[i], p = m.valeur; if (s) { s.style.transform = `translateY(${p * 130}px) scaleY(${1 + Math.abs(p) * 0.25})`; s.style.opacity = borner(1 - p * 1.3); } });
  e.firstChild.style.cssText = `opacity:${borner(1 - C.y.valeur)};transform:translateY(${C.y.valeur * 20}px)`;
  e.style.visibility = C.y.valeur > 0.99 && C.y.auRepos() ? 'hidden' : 'visible';
}

// --- Fenêtres --------------------------------------------------------------------------------------------------
const fenetres = [], bas = () => H - 92;
let active = null, z = 10, ensemble = false;
class Fenetre {
  constructor(id, cadreDe, garnir, options = {}) {
    Object.assign(this, { id, cadreDe, rangee: '', ouverte: false, ...options });
    const r = cadreDe();
    [this.x, this.y, this.l, this.h] = [r.x, r.y, r.l, r.h].map(v => M(v, 'vif'));
    this.p = M(0, 'vif', 0.001); this.q = M(0, 'souple', 0.001); this.rx = M(0, 'vif', 0.01); this.ry = M(0, 'vif', 0.01); this.k = M(1, 'vif', 0.0005); this.dx = M(0, 'vif'); this.dy = M(0, 'vif'); this.prise = M(1, 'vif', 0.0005);
    this.e = creer('section', `fenetre ${options.classe ?? ''}`, `<div class="dedans"></div><div class="poignee"><span class="nom"></span></div><button class="fermer"><svg viewBox="0 0 10 10"><path d="M1 1l8 8M9 1L1 9"/></svg></button>`);
    this.e.hidden = true; $('#fenetres').append(this.e); fenetres.push(this);
    this.e.querySelector('.fermer').addEventListener('click', e => { e.stopPropagation(); this.fermer(); });
    this.e.addEventListener('pointerdown', e => { if (ensemble) { e.stopPropagation(); vue(false); } activer(this); });
    const p = this.e.querySelector('.poignee');
    geste(p, q => { if (ensemble) return null; activer(this); this.prendre(q.x, q.y); return { bouge: (r, tps) => this.trainer(r.x, r.y, tps), fin: () => this.lacher() }; });
    p.addEventListener('dblclick', () => this.ranger(this.rangee === 'plein' ? '' : 'plein'));
    this.outil = garnir?.(this.e.querySelector('.dedans'), this);
  }
  get titre() { return this.nom ?? t(this.id); }
  poserCadre() { const r = this.cadreDe(); this.rangee = ''; this.x.poser(r.x); this.y.poser(r.y); this.l.poser(r.l); this.h.poser(r.h); }
  prendre(x, y) { this.g = { x, y, ox: x - this.x.valeur, oy: y - this.y.valeur, t: performance.now(), vx: 0, vy: 0, bouge: false }; this.prise.viser(1.025); }
  trainer(x, y, tps) {
    const g = this.g; if (!g || (!g.bouge && Math.hypot(x - g.x, y - g.y) < 4)) return;
    if (!g.bouge && this.rangee) { const r = this.cadreDe(), part = (x - this.x.valeur) / this.l.valeur; this.rangee = ''; this.l.viser(r.l); this.h.viser(r.h); g.ox = part * r.l; }
    const dt = Math.max(1, tps - g.t) / 1000, f = Math.min(1, dt / 0.045);
    if (g.bouge) { g.vx = melange(g.vx, (x - g.x) / dt, f); g.vy = melange(g.vy, (y - g.y) / dt, f); }
    Object.assign(g, { x, y, t: tps, bouge: true });
    this.x.suivre(x - g.ox, 0); this.y.suivre(Math.max(4, y - g.oy), 0);
    if (!Boucle.reduits) { this.ry.viser(borner(g.vx / 110, -14, 14)); this.rx.viser(borner(-g.vy / 130, -10, 10)); }
    pencher(L - x, H - y);
    proposer(x < 26 ? 'gauche' : x > L - 26 ? 'droite' : y < 10 ? 'plein' : '', this);
  }
  lacher() {
    const g = this.g; this.g = null; this.rx.viser(0); this.ry.viser(0); this.prise.viser(1); if (!g?.bouge) return;
    const cote = place.cote; proposer(''); if (cote) return this.ranger(cote);
    const vif = performance.now() - g.t > 90 ? 0 : 1; this.x.vitesse = g.vx * vif; this.y.vitesse = g.vy * vif;
    this.x.viser(borner(this.x.valeur + g.vx * vif * 0.17, 16 - this.l.cible * 0.3, L - 16 - this.l.cible * 0.7)); this.y.viser(borner(this.y.valeur + g.vy * vif * 0.17, 12, bas() - 90));
  }
  ranger(cote) { this.rangee = cote; const r = cote ? placeDe(cote) : this.cadreDe(); this.x.viser(r.x); this.y.viser(r.y); this.l.viser(r.l); this.h.viser(r.h); }
  ouvrir(depuis, retard = 0) {
    this.depuis = depuis ?? null; this.e.hidden = false; this.ouverte = true; if (retard) this.e.style.opacity = 0;
    this.p.viser(1, { ressort: 'vif', retard }); this.q.viser(1, { ressort: 'souple', retard: retard + 0.03 }); activer(this); this.outil?.entrer?.();
  }
  reduire() { this.p.viser(0, { ressort: 'souple', retard: 0.03 }); this.q.viser(0, { ressort: 'net' }); this.ouverte = false; activer(fenetres.filter(f => f.ouverte).sort((a, b) => b.e.style.zIndex - a.e.style.zIndex)[0] ?? null); }
  fermer() { this.reduire(); if (this.jetable) { fenetres.splice(fenetres.indexOf(this), 1); this.partie = true; partantes.add(this); } }
  dessiner() {
    if (this.e.hidden) return;
    const p = this.p.valeur, q = this.q.valeur, s = this.depuis ?? ancre(this.id), l = this.l.valeur, h = this.h.valeur, st = this.e.style, kk = this.k.valeur * this.prise.valeur;
    const lx = melange(s.l, l, q), ly = melange(s.h, h, p), X = melange(s.x + s.l / 2, this.x.valeur + l / 2, q) + this.dx.valeur, Y = melange(s.y + s.h, this.y.valeur + h, p) - ly / 2 + this.dy.valeur;
    st.width = `${l}px`; st.height = `${h}px`;
    st.transform = `translate(${X - l / 2}px,${Y - h / 2}px) perspective(1400px) rotateX(${this.rx.valeur}deg) rotateY(${this.ry.valeur}deg) scale(${Math.max(0.001, lx / l * kk)},${Math.max(0.001, ly / h * kk)})`;
    st.opacity = borner(p * 4);
    const plein = this.rangee === 'plein'; st.borderRadius = `${plein ? 22 : 18}px`;
    this.outil?.dessiner?.(l, h);
    if (!this.ouverte && this.p.auRepos() && this.q.auRepos()) { this.e.hidden = true; if (this.partie) { this.e.remove(); partantes.delete(this); } }
  }
}
const partantes = new Set();
const placeDe = c => ({ gauche: { x: 12, y: 12, l: L / 2 - 18, h: bas() - 12 }, droite: { x: L / 2 + 6, y: 12, l: L / 2 - 18, h: bas() - 12 }, plein: { x: 12, y: 12, l: L - 24, h: bas() - 12 } })[c];
const place = { cote: '', x: M(0), y: M(0), l: M(0), h: M(0), e: $('#place') };
function proposer(cote, f) {
  if (cote === place.cote) return;
  if (cote && !place.cote) for (const k of 'xylh') place[k].poser(f[k].valeur); place.cote = cote; place.e.hidden = !cote;
  if (cote) { const r = placeDe(cote); for (const k of 'xylh') place[k].viser(r[k], { ressort: 'vif' }); }
}
function activer(f) { if (f && f === active) return; active = f; if (f) { f.e.style.zIndex = ++z; B.visees(); } else B.visees(); }
function vue(oui) {
  ensemble = oui; const l = fenetres.filter(f => f.ouverte), n = l.length; if (!n) return;
  const col = portrait ? 1 : n > 3 ? Math.ceil(n / 2) : n, rg = Math.ceil(n / col), cl = (L - 40) / col, ch = (bas() - 20) / rg;
  l.forEach((f, i) => {
    const k = Math.min((cl - 44) / f.l.cible, (ch - 40) / f.h.cible, 1), r = Math.floor(i / col), nr = r === rg - 1 ? n - r * col : col, cx = L / 2 + ((i % col) - (nr - 1) / 2) * cl, cy = 16 + ch * (r + 0.5), o = { retard: cascade(i) * 1.6 };
    f.k.viser(oui ? k : 1, o); f.dx.viser(oui ? cx - f.x.cible - f.l.cible / 2 : 0, o); f.dy.viser(oui ? cy - f.y.cible - f.h.cible / 2 : 0, o);
  });
  if (V.ouvert) cadrer(oui ? 'recul' : 'bureau');
}

// --- Contenus -----------------------------------------------------------------------------------------------------
const BLOCS = [['t', '<h1>Le lendemain du contrat</h1>'], ['p1', 'Trois ateliers de Dakar embauchent pour une saison. Dans chacun, la date de fin est connue de tous. Ce qui se passe le lendemain l\'est beaucoup moins.'], ['p2', 'C\'est là que commencent les désaccords, et c\'est ce que ce mémoire raconte, à partir de douze entretiens menés sur place.'], ['c3', '<h2>Chapitre 3. Sept sur douze</h2>'], ['p3', 'Sept personnes disent être revenues travailler sans nouvel accord écrit. Elles pensaient que l\'ancien continuait.'], ['p4', 'Les autres n\'avaient pas posé la question. Deux seulement avaient photographié leur contrat.'], ['c4', '<h2>Ce que dit la règle</h2>'], ['p5', 'Le contrat à durée déterminée prend fin à l\'échéance du terme. Continuer au-delà change sa nature.']];
const ETATS = { now: ['t', 'p1', 'p2', 'c4', 'p5'], ch3: ['t', 'p1', 'p2', 'c3', 'p3', 'p4', 'c4', 'p5'], mat: ['t', 'p1', 'c4', 'p5'], hier: ['t', 'p1'] };
function documentVivant(hote, etat = 'now') {
  const page = hote.appendChild(creer('div', 'page')), blocs = BLOCS.map(([id, html]) => { const e = page.appendChild(creer('div', 'bloc', `<div>${html}</div>`)); return { id, e, m: null, eclat: M(0, 'ample', 0.004) }; });
  const o = { etat, large: 0,
    aller(n) { if (n === o.etat) return; o.etat = n; let r = 0; for (const b of blocs) if (b.m) { const vu = ETATS[n].includes(b.id), h = vu ? b.e.firstChild.offsetHeight : 0; if (b.m.cible !== h) { if (vu && !b.m.cible) { b.eclat.poser(1); b.eclat.viser(0, { retard: 0.25 }); } b.m.viser(h, { ressort: 'vif', retard: cascade(r++) }); } } },
    dessiner() {
      const w = page.clientWidth; if (w && w !== o.large) { o.large = w; for (const b of blocs) { const h = ETATS[o.etat].includes(b.id) ? b.e.firstChild.offsetHeight : 0; if (!b.m) b.m = M(h, 'vif'); else if (b.m.auRepos()) b.m.valeur = b.m.cible = h; else b.m.cible = h; } }
      for (const b of blocs) if (b.m) { const v = Math.max(0, b.m.valeur), p = v / (b.e.firstChild.offsetHeight || 1); b.e.style.height = `${v}px`; b.e.firstChild.style.cssText = `transform:translateY(${(p - 1) * 24}px);opacity:${borner(p * 1.4 - 0.4)}`; b.e.style.background = b.eclat.valeur > 0.004 ? `rgb(255 200 0 / ${borner(b.eclat.valeur) * 0.55})` : ''; }
    } };
  return o;
}
function photos(hote) {
  const g = hote.appendChild(creer('div', 'galerie')), noms = ['Corniche', 'Lac', 'Dunes', 'Minuit', 'Matin rose', 'Casamance'], vues = [0, 1, 2, 3, 4, 5].map(i => { const e = g.appendChild(creer('div', 'photo', `<canvas></canvas><p>${noms[i]}</p>`)); paysage(e.firstChild, i); return { e, x: M(0, 'vif'), y: M(0, 'vif'), l: M(0, 'vif'), h: M(0, 'vif') }; });
  let choisie = -1, taille = '';
  const range = pose => {
    const l = g.clientWidth, h = g.clientHeight, ec = 10, cl = (l - ec * 2) / 3, ch = (h - ec) / 2;
    vues.forEach((v, i) => { const c = choisie === i ? { x: 0, y: 0, l, h } : choisie < 0 ? { x: (i % 3) * (cl + ec), y: Math.floor(i / 3) * (ch + ec), l: cl, h: ch } : { x: (i % 3) * (cl + ec) + cl * 0.2, y: Math.floor(i / 3) * (ch + ec) + ch * 0.2, l: cl * 0.6, h: ch * 0.6 }; if (i === choisie) v.e.style.zIndex = ++z; for (const k of 'xylh') pose ? v[k].poser(c[k]) : v[k].viser(c[k], { retard: i === choisie ? 0 : cascade(i) * 0.6 }); });
  };
  const o = { choisir(i) { choisie = choisie === i ? -1 : i; range(); }, dessiner() { const c = `${g.clientWidth}×${g.clientHeight}`; if (c !== taille) { taille = c; range(true); }
    for (const [i, v] of vues.entries()) { const gd = borner((v.l.valeur - 200) / 300); v.e.style.cssText = `z-index:${v.e.style.zIndex || 0};transform:translate(${v.x.valeur}px,${v.y.valeur}px);width:${Math.max(0, v.l.valeur)}px;height:${Math.max(0, v.h.valeur)}px;border-radius:${melange(14, 12, gd)}px`; v.e.lastChild.style.opacity = i === choisie ? gd : 0; } } };
  vues.forEach((v, i) => v.e.addEventListener('click', () => { if (!ensemble) o.choisir(i); }));
  return o;
}
function musique(hote) {
  const m = hote.appendChild(creer('div', 'musique', `<canvas class="pochette"></canvas><div class="voile"></div><div class="t"><b></b><span></span></div><div class="onde"></div><div class="commandes"><button class="rond"></button><span class="mesure"></span></div>`)); paysage(m.querySelector('.pochette'), 4, 720, 900);
  const onde = m.querySelector('.onde'), N = 42, barres = [...Array(N)].map((_, i) => ({ e: onde.appendChild(creer('i')), h: M(0.1, 'vif', 0.004), base: 0.25 + 0.75 * Math.abs(Math.sin(i * 0.7) * Math.sin(i * 0.23 + 1)) }));
  const tete = M(0.32, 'souple', 0.0005); let joue = false, minuteur = 0, pas = 0;
  const o = { tete, get joue() { return joue; },
    jouer(oui) { joue = oui; clearInterval(minuteur); m.querySelector('.rond').innerHTML = oui ? '<svg viewBox="0 0 18 18"><rect x="3" y="2" width="4" height="14" rx="1.500"/><rect x="11" y="2" width="4" height="14" rx="1.500"/></svg>' : '<svg viewBox="0 0 18 18"><path d="M4 2.500v13a1 1 0 0 0 1.500.900l10-6.500a1 1 0 0 0 0-1.800l-10-6.500A1 1 0 0 0 4 2.500z"/></svg>';
      const bat = () => { pas++; barres.forEach((b, i) => b.h.viser(joue ? borner(b.base * (0.55 + 0.5 * Math.sin(pas * 1.7 + i * 0.55) + 0.25 * Math.sin(pas * 2.9 + i * 1.3)), 0.08) : b.base * 0.35)); if (joue) tete.viser(borner(tete.cible + 0.0009)); }; bat(); if (oui && !Boucle.reduits) minuteur = setInterval(bat, 130); },
    entrer() { if (!joue) o.jouer(true); },
    textes() { m.querySelector('.t b').textContent = t('piste'); m.querySelector('.t span').textContent = t('artiste'); },
    dessiner(l) { const w = l - 48, pasX = w / N, s = Math.round(tete.valeur * 214); m.querySelector('.commandes span').textContent = `${Math.floor(s / 60)}:${String(s % 60).padStart(2, '0')}`; barres.forEach((b, i) => { b.e.style.left = `${i * pasX}px`; b.e.style.transform = `scaleY(${Math.max(0.05, b.h.valeur)})`; b.e.style.opacity = i / N < tete.valeur ? 1 : 0.4; b.e.style.background = Math.abs(i / N - tete.valeur) < 0.6 / N ? '#FFC800' : '#fff'; }); } };
  m.querySelector('.rond').addEventListener('click', () => o.jouer(!joue));
  geste(onde, q => { const va = r => { const c = onde.getBoundingClientRect(), s = scene.getBoundingClientRect(), p = borner((r.x - (c.left - s.left) / echelle) / (c.width / echelle)); tete.viser(p, { ressort: 'net' }); barres.forEach((b, i) => { b.h.vitesse += 6 * Math.exp(-(((i / N - p) * 12) ** 2)); b.h.viser(b.h.cible); }); }; va(q); return { bouge: va }; });
  o.jouer(false); return o;
}
const envoi = { ko: M(0, 'souple', 0.4), sort: M(0, 'vif', 0.002), niveau: M(0, 'souple', 0.001), en: false, minuteur: 0, mot: 'poids' };
function web(hote) {
  const w = hote.appendChild(creer('div', 'web', `<div class="depot"><div class="niveau"></div>${tuile('sort').replace('class="tuile"', 'width="72" height="72"')}<b></b><button class="bouton"></button></div>`));
  w.querySelector('.bouton').addEventListener('click', () => envoi.en ? couper() : envoyer());
  return { textes() { w.querySelector('b').textContent = t(envoi.mot); w.querySelector('.bouton').textContent = t(envoi.en ? 'couper' : 'deposer'); }, dessiner() { w.querySelector('.niveau').style.transform = `scaleY(${borner(envoi.niveau.valeur)})`; w.querySelector('b').style.color = envoi.niveau.valeur > 0.45 ? '#fff' : ''; } };
}
function envoyer() {
  if (envoi.en) return; envoi.en = true; envoi.mot = 'poids'; envoi.ko.poser(0); envoi.niveau.poser(0); envoi.sort.viser(1); W.web.outil.textes(); let r = 0;
  envoi.minuteur = setInterval(() => { r = Math.min(3400, r + 120 + 70 * Math.sin(r)); envoi.ko.viser(r); envoi.niveau.viser(r / 3400); if (r >= 3400) { clearInterval(envoi.minuteur); envoi.mot = 'parti'; W.web.outil.textes(); setTimeout(() => { if (envoi.en) { envoi.en = false; envoi.sort.viser(0, { ressort: 'souple' }); W.web.outil.textes(); envoi.niveau.viser(0, { retard: 1 }); } }, 1100); } }, 130);
}
function couper() { clearInterval(envoi.minuteur); envoi.en = false; envoi.mot = 'coupe'; envoi.sort.viser(0, { ressort: 'net' }); envoi.niveau.viser(0, { ressort: 'vif' }); W.web.outil.textes(); }
function dessinerGoutte() {
  const e = $('#goutte'), p = envoi.sort.valeur, vue = p > 0.01; if (e.hidden === vue) { e.hidden = !vue; if (vue) e.innerHTML = '<svg viewBox="0 0 24 24"><path d="M4 15v5h16v-5"/><path class="f" d="M12 16V4M7 9l5-5 5 5"/></svg><span class="mesure"></span>'; } if (!vue) return;
  const w = 146; e.querySelector('span').textContent = t('ko', Math.round(envoi.ko.valeur)); e.style.width = `${w}px`;
  const bx = L / 2 - B.l.valeur / 2, px = melange(bx + 20, portrait ? L / 2 - w / 2 : bx - w - 12, p), py = H - 14 - 58 - (portrait ? 66 * p : 0); e.style.transform = `translate(${px}px,${py}px) scale(${0.5 + 0.5 * p},${0.8 + 0.2 * p})`; e.style.opacity = borner(p * 3);
  e.querySelector('.f').style.transform = `translateY(${Math.sin(envoi.ko.valeur / 130) * 1.6}px)`;
}
function fichiers(hote) {
  const g = hote.appendChild(creer('div', 'fichiers')), noms = [['Cours', 0], ['Factures atelier', 0], ['Mémoire', 1], ['Demande de bourse corrigée par Mme Ndiaye (2)', 1], ['Affiche A3', 2], ['Budget 2027', 1], ['Voyage', 2], ['Relevé de notes', 1]];
  const forme = (k, i) => k === 0 ? '<svg class="forme" viewBox="0 0 84 84"><path d="M8 20a8 8 0 0 1 8-8h18a16 16 0 0 1 16 12H8z" fill="#5E7F93"/><path d="M4 28h76v36a12 12 0 0 1-12 12H16A12 12 0 0 1 4 64z" fill="#9FC0D2"/><path d="M4 28h76v3H4z" fill="#fff" opacity=".5"/></svg>' : k === 1 ? '<svg class="forme" viewBox="0 0 84 84"><path d="M16 4h32v24h24v44a8 8 0 0 1-8 8H16a8 8 0 0 1-8-8V12a8 8 0 0 1 8-8z" fill="#fff" stroke="#0C182026"/><path d="M52 4a20 20 0 0 1 20 20H52z" fill="#FF7A55"/><path d="M20 44h40M20 54h40M20 64h24" stroke="#0C182040" stroke-width="4" stroke-linecap="round"/></svg>' : `<canvas class="forme" data-p="${i}" style="border-radius:16px"></canvas>`;
  const objets = noms.map(([n, k], i) => { const e = g.appendChild(creer('div', 'objet', `${forme(k, i)}<span class="nom">${n}</span>`)); const c = e.querySelector('canvas'); if (c) paysage(c, i % 6, 168, 168); return { e, x: M(0, 'vif'), y: M(0, 'vif'), s: M(1, 'vif', 0.001) }; });
  let taille = '', choix = -1;
  const range = pose => { const c = Math.max(2, Math.floor(g.clientWidth / 138)), pasX = g.clientWidth / c; objets.forEach((o, i) => { if (o.pris) return; const x = (i % c) * pasX + (pasX - 132) / 2, y = Math.floor(i / c) * 158; pose ? (o.x.poser(x), o.y.poser(y)) : (o.x.viser(x), o.y.viser(y)); }); };
  objets.forEach((o, i) => geste(o.e, q => { if (ensemble) return null; activer(W.fichiers); choix = i; objets.forEach((p, j) => p.e.classList.toggle('choisi', j === i)); const ox = q.x - o.x.valeur, oy = q.y - o.y.valeur; o.pris = true; o.s.viser(1.12); o.e.style.zIndex = ++z; let vx = 0, vy = 0;
    return { bouge(r) { vx = (r.x - ox - o.x.valeur) * 60; vy = (r.y - oy - o.y.valeur) * 60; o.x.suivre(r.x - ox, 0); o.y.suivre(r.y - oy, 0); }, fin() { o.pris = false; o.s.viser(1); o.x.vitesse = borner(vx, -3000, 3000); o.y.vitesse = borner(vy, -3000, 3000); range(); } }; }));
  return { entrer() { objets.forEach((o, i) => { o.s.poser(0.4); o.s.viser(1, { retard: 0.05 + i * 0.022 }); }); }, dessiner() { const c = `${g.clientWidth}`; if (c !== taille) { const p = !taille; taille = c; range(p); } for (const o of objets) o.e.style.transform = `translate(${o.x.valeur}px,${o.y.valeur}px) scale(${o.s.valeur})`; } };
}

// --- La Barre -------------------------------------------------------------------------------------------------------
const APPS = ['ecrire', 'photos', 'musique', 'web', 'fichiers'], NOMS_L = {};
const B = {
  e: $('#barre'), mode: '', l: M(64, 'vif'), h: M(64, 'vif'), y: M(140, 'vif'), sx: M(0, 'vif'), volets: { verrou: M(0, 'souple', 0.003), apps: M(0, 'souple', 0.003), recherche: M(0, 'souple', 0.003), fil: M(0, 'souple', 0.003), reglages: M(0, 'souple', 0.003) },
  apps: {}, coulee: new Coulee(0, 0), soufreH: M(0, 'vif', 0.003), survol: null,
  etatsL: () => portrait ? 86 : 178,
  largeur() { return 72 + APPS.reduce((s, a) => s + this.apps[a].l.cible, 0) + 8 + this.etatsL(); },
  visees() { // positions finales : le soufre vise où l'application sera, pas où elle est
    let x = 64; const id = active?.id?.startsWith('copie') ? 'ecrire' : active?.id;
    for (const a of APPS) { const o = this.apps[a]; if (!o) return; const c = a === id ? 62 + (NOMS_L[a] ?? 60) + 6 : 54; o.l.viser(c, { ressort: 'vif' }); if (a === id) { this.coulee.couler(x, x + c - 6); } x += c; o.p.viser(W[a]?.ouverte ? 1 : 0); }
    this.soufreH.viser(id ? 1 : 0); if (this.mode === 'apps') this.l.viser(this.largeur());
  },
  aller(mode, { ressort = 'vif' } = {}) {
    const avant = this.mode; if (mode === avant) return; this.mode = mode;
    for (const [n, m] of Object.entries(this.volets)) m.viser(n === mode ? 1 : 0, { ressort: n === mode ? 'souple' : 'net', retard: n === mode ? 0.05 : 0 });
    for (const n of Object.keys(this.volets)) $(`#v-${n}`).style.pointerEvents = n === mode ? '' : 'none';
    if (mode === 'recherche') { const w = Math.min(640, L - 24); $('#v-recherche').style.cssText += `;width:${w}px;margin-left:${-w / 2}px`; }
    const [l, h] = { verrou: [340, 64], apps: [this.largeur(), 64], recherche: [Math.min(640, L - 24), R.hauteur()], fil: [Math.min(880, L - 24), 168], reglages: [400, 404] }[mode];
    this.l.viser(l, { ressort }); this.h.viser(h, { ressort });
    if (mode === 'recherche') R.entrer(); if (avant === 'recherche') $('#requete').blur(); if (avant === 'fil') F.sortir(); if (mode === 'fil') F.entrer();
  },
  dessiner() {
    const l = Math.max(40, this.l.valeur), h = Math.max(40, this.h.valeur), st = this.e.style;
    st.width = `${l}px`; st.height = `${h}px`; st.borderRadius = `${melange(24, 34, borner((h - 64) / 140))}px`; st.transform = `translate(${L / 2 - l / 2 + this.sx.valeur}px,${H - 14 - h + this.y.valeur}px)`;
    for (const [n, m] of Object.entries(this.volets)) { const e = $(`#v-${n}`), p = m.valeur, s = 0.94 + 0.06 * p; e.style.visibility = p < 0.01 ? 'hidden' : ''; e.style.opacity = borner(p * 1.6 - 0.6); e.style.transform = `translateY(${(1 - p) * 18}px) scale(${s})`; }
    let x = 64; const larg = 72 + APPS.reduce((s, a) => s + this.apps[a].l.valeur, 0) + 8 + this.etatsL(), v = $('#v-apps').style; v.width = `${larg}px`; v.marginLeft = `${-larg / 2}px`; v.height = '64px';
    for (const a of APPS) {
      const o = this.apps[a], w = o.l.valeur; o.x = x; o.e.style.width = `${w}px`; o.e.style.transform = `translateX(${x}px)`;
      const prox = this.survol == null ? 0 : Math.exp(-(((this.survol - x - 24) / 46) ** 2)); if (Math.abs(o.leve.cible - prox) > 0.01) o.leve.viser(prox);
      o.t.style.transform = `translateY(${-o.leve.valeur * 5 + o.saut.valeur}px) scale(${(1 + o.leve.valeur * 0.13) * o.appui.valeur})`;
      o.n.style.opacity = borner((w - 60) / ((NOMS_L[a] ?? 60) + 6) * 1.5 - 0.5); o.i.style.opacity = o.p.valeur * borner(1 - (w - 54) / 30); x += w;
    }
    const s = $('#soufre').style, k = this.soufreH.valeur; s.transform = `translate(${this.coulee.debut}px,${8 + 24 * (1 - k)}px)`; s.width = `${Math.max(0, this.coulee.fin - this.coulee.debut)}px`; s.height = `${48 * Math.max(0, k)}px`; s.borderRadius = '17px';
  },
};
function ancre(id) { const a = B.apps[id?.startsWith('copie') ? 'ecrire' : id]; return { x: L / 2 - B.l.valeur / 2 + (a?.x ?? 64) + 4, y: H - 14 - 60, l: 40, h: 40 }; }
function barreGarnir() {
  $('#apps').replaceChildren(...APPS.map(a => {
    const e = creer('button', 'app', `${tuile(a)}<span class="nom">${t(a)}</span><i></i>`); e.setAttribute('aria-label', t(a)); const vieux = B.apps[a];
    B.apps[a] = { e, t: e.firstChild, n: e.querySelector('.nom'), i: e.lastChild, x: vieux?.x ?? 0, l: vieux?.l ?? M(54, 'vif'), leve: vieux?.leve ?? M(0, 'vif', 0.004), appui: vieux?.appui ?? M(1, 'vif', 0.002), saut: vieux?.saut ?? M(0, 'vif', 0.05), p: vieux?.p ?? M(0, 'souple', 0.01) };
    e.addEventListener('pointerdown', () => B.apps[a].appui.viser(0.82, { ressort: 'net' })); for (const n of ['pointerup', 'pointerleave', 'pointercancel']) e.addEventListener(n, () => B.apps[a].appui.viser(1, { ressort: 'vif' }));
    e.addEventListener('click', () => lancer(a)); return e;
  }));
  for (const a of APPS) NOMS_L[a] = Math.ceil(B.apps[a].n.getBoundingClientRect().width / echelle / (0.94 + 0.06 * B.volets.apps.valeur)) || NOMS_L[a];
  $('#etats').innerHTML = `${portrait ? '' : '<svg viewBox="0 0 19 19"><path d="M9.500 3a13 13 0 0 1 9 3.600l-2 2.100a10 10 0 0 0-14 0l-2-2.100A13 13 0 0 1 9.500 3z"/><path d="M9.500 8.400a7.600 7.600 0 0 1 5.300 2.100l-2.100 2.200a4.600 4.600 0 0 0-6.400 0L4.200 10.500a7.600 7.600 0 0 1 5.300-2.100z"/><circle cx="9.500" cy="15.200" r="1.900"/></svg><svg viewBox="0 0 26 19" style="width:26px"><rect x="1" y="4" width="20" height="11" rx="3.500" fill="none" stroke="currentColor" stroke-width="2"/><rect x="4" y="7" width="11.500" height="5" rx="1.200"/><rect x="23" y="7.500" width="2.500" height="4" rx="1"/></svg>'}<span class="heure mesure">${C.texte}</span>`;
  $('#etats').setAttribute('aria-label', t('reglage')); $('#cran').setAttribute('aria-label', t('chercher'));
}
function lancer(a) {
  if (B.mode !== 'apps') B.aller('apps'); if (ensemble) vue(false); const f = W[a];
  if (!f.ouverte) { B.apps[a].saut.vitesse = -260; B.apps[a].saut.viser(0); f.ouvrir(); } else if (f === active) f.reduire(); else activer(f);
}

// --- Recherche --------------------------------------------------------------------------------------------------------
const lumiere = M(100, 'souple', 0.05), son = M(60, 'souple', 0.05), norme = s => s.toLowerCase().normalize('NFD').replace(/[\u0300-\u036f]/g, '');
const R = {
  items: [], choix: 0, soufre: new Coulee(0, 60), jauge: M(100), hauteur() { return Math.min(6, this.items.length) * 60 + 10 + 72; },
  entrer() { this.items = []; $('#requete').value = ''; $('#v-recherche .liste').replaceChildren(creer('div', 'soufre')); this.chercher(); $('#requete').focus({ preventScroll: true }); },
  chercher() {
    const q = $('#requete').value.trim(), n = norme(q), nb = n.match(/(\d{1,3})\s*%?$/), mot = n.replace(/\s*\d+\s*%?$/, '') || (nb ? '' : n), hote = $('#v-recherche .liste'), nuit = D.heure.cible > 0.6;
    const tout = [...APPS.map(a => ({ id: a, ic: a, nom: t(a), quoi: t('app'), mots: a, fait: () => { if (!W[a].ouverte) W[a].ouvrir(); else activer(W[a]); } })), { id: 'lum', ic: 'reglage', nom: t('lumiere'), quoi: t('reglage'), mots: 'luminosite lumiere brightness ecran', valeur: nb ? borner(+nb[1], 10, 100) : null, fait() { if (this.valeur != null) lumiere.viser(this.valeur); } }, { id: 'nuit', ic: 'reglage', nom: t(nuit ? 'jour' : 'nuit'), quoi: t('reglage'), mots: 'nuit jour night day theme sombre soleil', fait: () => soleil(nuit ? 1 / 3 : 1) }, { id: 'expo', ic: 'ecrire', nom: 'Lumières de la ville, exposé', quoi: t('fichier'), mots: 'lumieres ville expose' }, { id: 'bourse', ic: 'ecrire', nom: 'Demande de bourse corrigée par Mme Ndiaye', quoi: t('fichier'), mots: 'demande bourse ndiaye' }];
    const res = tout.filter(r => mot ? norme(`${r.nom} ${r.mots}`).split(/[^a-z0-9]+/).some(m => m.startsWith(mot.split(' ')[0])) : APPS.includes(r.id)).sort((a, b) => (b.id === 'lum') - (a.id === 'lum')).slice(0, 5);
    if (q) res.push({ id: 'web', ic: 'sort', nom: t('webq', q), quoi: t('sort'), fait: () => { if (!W.web.ouverte) W.web.ouvrir(); else activer(W.web); } });
    const N = res.length, anciens = new Map(this.items.map(i => [i.id, i]));
    this.items = res.map((r, i) => { const y = (N - 1 - i) * 60, a = anciens.get(r.id); anciens.delete(r.id); const e = a?.e ?? hote.appendChild(creer('div', 'ligne')); const html = `${tuile(r.ic)}<span class="nom"></span><span class="quoi">${r.valeur != null ? t('devient', Math.round(lumiere.cible), r.valeur) : r.quoi}</span>`; if (!a || a.val !== r.valeur || a.nom !== r.nom) { e.innerHTML = html; e.querySelector('.nom').textContent = r.nom; if (r.valeur != null) e.append(creer('div', 'trait')); } const m = a?.m ?? M(y + 50, 'vif'), o = a?.o ?? M(0, 'souple', 0.01); m.viser(y, { retard: a ? 0 : cascade(i) }); o.viser(1, { retard: a ? 0 : cascade(i) }); const it = { ...r, e, m, o, val: r.valeur }; e.onclick = () => { this.viser(this.items.indexOf(it)); this.agir(); }; e.onpointerenter = ev => { if (ev.pointerType === 'mouse' && !visite.active) this.viser(this.items.indexOf(it)); }; return it; });
    for (const a of anciens.values()) a.e.remove();
    hote.style.height = `${N * 60}px`; if (B.mode === 'recherche') B.h.viser(this.hauteur()); this.choix = 0; this.soufre.poser(Math.max(0, N - 1) * 60, Math.max(0, N - 1) * 60 + 60); if (res[0]?.valeur != null) this.jauge.viser(res[0].valeur, { ressort: 'vif' }); else this.jauge.poser(lumiere.cible); this.peindre();
  },
  viser(i) { if (!this.items[i]) return; this.choix = i; const y = this.items[i].m.cible; this.soufre.couler(y, y + 60); this.peindre(); },
  peindre() { this.items.forEach((r, i) => r.e.classList.toggle('vise', i === this.choix)); },
  agir() { const r = this.items[this.choix]; B.aller('apps'); r?.fait?.(); },
  dessiner() { if (B.volets.recherche.valeur < 0.01) return; const s = $('#v-recherche .soufre'); if (s) s.style.cssText = `transform:translateY(${this.soufre.debut}px);height:${this.items.length ? this.soufre.fin - this.soufre.debut : 0}px`; for (const r of this.items) { r.e.style.transform = `translateY(${r.m.valeur}px)`; r.e.style.opacity = borner(r.o.valeur); const j = r.e.querySelector('.trait'); if (j) j.style.width = `${borner(this.jauge.valeur, 0, 100)}%`; } },
};
$('#requete').addEventListener('input', () => R.chercher());

// --- Le Fil : le temps est une distance ---------------------------------------------------------------------------------
const F = {
  temps: [{ x: 0.06, etat: 'hier', h: 'hier', mot: 'n44', haut: 26 }, { x: 0.40, etat: 'mat', h: '10:48', mot: 'n47b', haut: 32 }, { x: 0.58, etat: 'ch3', h: '11:20', mot: 'n52', haut: 52 }, { x: 0.82, etat: 'now', h: '14:02', mot: 'perdu', haut: 34 }, { x: 0.95, etat: 'now', h: 'maintenant', mot: 'n47', haut: 34 }],
  tete: M(0.95, 'vif', 0.0004), i: 4, piles: [0, 1, 2].map(() => ({ e: creer('div', 'fantome'), p: M(0, 'vif', 0.002) })), piste: $('#v-fil .piste'),
  lib(x) { return x.h === 'hier' || x.h === 'maintenant' ? t(x.h) : x.h; },
  batir() { this.piste.querySelectorAll('i, em').forEach(e => e.remove()); for (const x of this.temps) { x.e = this.piste.appendChild(creer('i')); x.e.style.height = `${x.haut}px`; const m = this.piste.appendChild(creer('em', 'mesure')); m.textContent = this.lib(x); x.m = m; x.s ??= M(1, 'vif', 0.003); } this.petits ??= [...Array(46)].map((_, i) => 0.02 + i * 0.0213); this.traits = this.petits.map(x => { const e = this.piste.appendChild(creer('i')); e.style.cssText = `height:8px;width:2px;opacity:${x > 0.24 && x < 0.31 ? 0 : 0.35}`; return { x, e, s: M(1, 'vif', 0.01) }; }); this.dire(); },
  dire() { const x = this.temps[this.i]; $('#v-fil b').textContent = this.lib(x); $('#v-fil span').textContent = t(x.mot); const b = $('#v-fil button'); b.textContent = t('acote'); b.style.visibility = this.i === 4 ? 'hidden' : ''; },
  viser(i, bouge = true) { this.i = i; if (bouge) this.tete.viser(this.temps[i].x, { ressort: 'vif' }); W.ecrire.outil.aller(this.temps[i].etat); this.piles.forEach((q, k) => q.p.viser(4 - i > k ? 1 : 0, { retard: k * 0.03 })); this.dire(); },
  entrer() { const f = W.ecrire; if (!f.ouverte) f.ouvrir(); activer(f); f.e.before(...this.piles.map(p => p.e)); this.garde = { x: f.x.cible, y: f.y.cible, l: f.l.cible, h: f.h.cible, r: f.rangee }; const l = Math.min(760, L - 40), h = Math.min(H - 290, 640); f.rangee = ''; f.x.viser(L / 2 - l / 2); f.y.viser(64); f.l.viser(l); f.h.viser(h); for (const g of fenetres) if (g !== f && g.ouverte) { g.k.viser(0.86); g.dx.viser((g.x.cible + g.l.cible / 2 < L / 2 ? -1 : 1) * 90); g.efface = true; } this.i = 4; this.tete.poser(0.95); this.dire(); cadrer('recul'); },
  sortir() { const f = W.ecrire, g = this.garde; if (g) { f.x.viser(g.x); f.y.viser(g.y); f.l.viser(g.l); f.h.viser(g.h); f.rangee = g.r; } this.piles.forEach(p => p.p.viser(0, { ressort: 'net' })); for (const w of fenetres) if (w.efface) { w.efface = false; w.k.viser(1); w.dx.viser(0); } f.outil.aller('now'); if (V.ouvert) cadrer('bureau'); },
  acote() { const x = this.temps[this.i]; if (this.i === 4) return; const l = portrait ? L - 60 : 560, c = new Fenetre(`copie${z}`, () => ({ x: portrait ? 30 : 60, y: 70, l, h: Math.min(560, bas() - 90) }), h => documentVivant(h, x.etat), { nom: `${t('ecrire')}, ${this.lib(x)}`, jetable: true }); c.e.querySelector('.poignee .nom').textContent = c.titre; const f = W.ecrire; const s = { x: f.x.valeur, y: f.y.valeur, l: f.l.valeur, h: f.h.valeur }; B.aller('apps'); if (!portrait) { this.garde = null; f.viserCadre?.(); f.x.viser(L - 60 - 620); f.y.viser(40); f.l.viser(620); f.h.viser(bas() - 60); } c.ouvrir(s); c.p.poser(0.999); c.q.poser(0.999); c.x.poser(s.x); c.y.poser(s.y); c.l.poser(s.l); c.h.poser(s.h); c.ranger(''); c.p.viser(1); c.q.viser(1); return c; },
  dessiner() {
    if (B.volets.fil.valeur > 0.01) {
      const w = Math.min(880, L - 24), e = $('#v-fil'), X = x => 24 + x * (w - 48); e.style.width = `${w}px`; e.style.marginLeft = `${-w / 2}px`; e.style.height = '168px';
      const tx = this.tete.valeur; $('#v-fil .tete').style.transform = `translateX(${X(tx) - 6}px) scaleX(${1 + Math.min(1.2, Math.abs(this.tete.vitesse) * 0.5)})`;
      for (const x of this.temps) { const pr = Math.exp(-(((x.x - tx) / 0.035) ** 2)); x.e.style.left = `${X(x.x) - 2}px`; x.e.style.transform = `scaleY(${1 + pr * 0.1})`; x.m.style.left = `${borner(X(x.x), 34, w - 44)}px`; x.m.style.color = pr > 0.5 ? '#fff' : ''; }
      for (const q of this.traits ?? []) { const pr = Math.exp(-(((q.x - tx) / 0.045) ** 2)); q.e.style.left = `${X(q.x) - 1}px`; q.e.style.transform = `scaleY(${1 + pr * 2.6})`; }
    }
    const f = W.ecrire; this.piles.forEach((q, k) => { const p = q.p.valeur, s = q.e.style; q.e.hidden = p < 0.01; if (p < 0.01) return; s.zIndex = (+f.e.style.zIndex || 1) - 1 - k; s.width = `${f.l.valeur}px`; s.height = `${f.h.valeur * 0.6}px`; s.transform = `translate(${f.x.valeur}px,${f.y.valeur - (k + 1) * 17 * p}px) scale(${1 - (k + 1) * 0.045 * p})`; s.opacity = borner(p * 1.5) * (0.82 - k * 0.24); });
  },
};
geste(F.piste, q => { const va = r => { const w = Math.min(880, L - 24), x = borner((r.x - (L - w) / 2 - 24) / (w - 48), 0.02, 0.98); F.tete.viser(x, { ressort: 'net' }); let m = 0; F.temps.forEach((v, i) => { if (Math.abs(v.x - x) < Math.abs(F.temps[m].x - x)) m = i; }); if (m !== F.i) F.viser(m, false); }; va(q); return { bouge: va, fin: () => F.viser(F.i) }; });
$('#v-fil button').addEventListener('click', () => F.acote());

// --- Réglages --------------------------------------------------------------------------------------------------------------
const G = { astre: M(1 / 3, 'vif', 0.001), etir: M(0, 'vif', 0.05) };
function soleil(h) { D.heure.viser(h); G.astre.viser(h, { ressort: 'vif' }); }
function reglagesGarnir() {
  const v = $('#v-reglages'); v.innerHTML = `<div class="reglage" id="soleil" style="top:16px"><canvas></canvas><span>${t('soleil')}</span><div class="astre"></div></div>${[['lumiere', lumiere, 146], ['son', son, 220]].map(([n, , y]) => `<div class="reglage" data-r="${n}" style="top:${y}px"><div class="plein"></div><span>${t(n)}</span><span class="val mesure"></span></div>`).join('')}<div class="bascules">${[['wifi', 1, '<path d="M12 4a16 16 0 0 1 11 4.500l-2.600 2.600a12.500 12.500 0 0 0-16.800 0L1 8.500A16 16 0 0 1 12 4z"/><path d="M12 11a9 9 0 0 1 6.300 2.500l-2.600 2.700a5.300 5.300 0 0 0-7.400 0l-2.600-2.700A9 9 0 0 1 12 11z"/><circle cx="12" cy="19.500" r="2.300"/>'], ['silence', 0, '<path d="M14 2a10.500 10.500 0 1 0 8 15A9.500 9.500 0 0 1 14 2z"/>'], ['mouvement', Boucle.reduits, '<path d="M3 3h5v18H3z"/><path d="M11 5a7 7 0 0 1 0 14z"/>']].map(([n, o, d]) => `<button class="bascule" data-b="${n}" aria-pressed="${!!o}"><svg viewBox="0 0 24 24">${d}</svg><span>${t(n)}</span></button>`).join('')}</div>`;
  const c = v.querySelector('canvas'), x = c.getContext('2d'); c.width = 736; c.height = 236; const g = x.createLinearGradient(0, 0, 736, 0); for (const [p, k] of [[0, '#F0A78F'], [0.33, '#5CC2C8'], [0.66, '#E2522A'], [1, '#0B1A2C']]) g.addColorStop(p, k); x.fillStyle = g; x.fillRect(0, 0, 736, 236); x.strokeStyle = '#ffffff66'; x.lineWidth = 3; x.setLineDash([2, 9]); x.lineCap = 'round'; x.beginPath(); for (let i = 0; i <= 60; i++) x.lineTo(60 + i / 60 * 616, 190 - Math.sin(i / 60 * Math.PI) * 74); x.stroke();
  const prop = (e, r) => { const b = e.getBoundingClientRect(), s = scene.getBoundingClientRect(); return (r.x - (b.left - s.left) / echelle) / (b.width / echelle); };
  geste($('#soleil'), q => { const va = r => soleil(borner((prop($('#soleil'), r) * 368 - 30) / 308)); va(q); return { bouge: va }; });
  for (const [n, m] of [['lumiere', lumiere], ['son', son]]) { const e = v.querySelector(`[data-r=${n}]`); geste(e, q => { const va = r => { const p = prop(e, r); m.viser(borner(p, n === 'lumiere' ? 0.1 : 0, 1) * 100, { ressort: 'net' }); }; va(q); return { bouge: va }; }); }
  v.querySelectorAll('.bascule').forEach(b => b.addEventListener('click', () => { const o = b.getAttribute('aria-pressed') !== 'true'; b.setAttribute('aria-pressed', o); if (b.dataset.b === 'mouvement') reduire(o); }));
}
function dessinerReglages() {
  $('#ombre').style.opacity = (1 - borner(lumiere.valeur / 100)) * 0.75; if (B.volets.reglages.valeur < 0.01) return;
  const h = G.astre.valeur; $('#soleil .astre').style.transform = `translate(${30 + h * 308 - 22}px,${95 - Math.sin(borner(h) * Math.PI) * 37 - 22}px)`;
  for (const [n, m] of [['lumiere', lumiere], ['son', son]]) { const e = $(`[data-r=${n}]`); e.querySelector('.plein').style.transform = `scaleX(${borner(m.valeur / 100)})`; e.querySelector('.val').textContent = `${Math.round(m.valeur)}`; }
}

// --- Verrou, ouverture ---------------------------------------------------------------------------------------------------------
const V = { ouvert: false, perles: [] };
function invite(mot) { $('#v-verrou .invite').textContent = t(mot); }
function taper(c) { $('#phrase').value += c; perler(); }
function perler() {
  const n = Math.min(16, $('#phrase').value.length), hote = $('#v-verrou .perles');
  while (V.perles.length < n) { const e = hote.appendChild(creer('div', 'perle')); V.perles.push({ e, x: M(170, 'vif'), s: M(0, 'vif', 0.004) }); }
  V.perles.forEach((p, i) => { p.s.viser(i < n ? 1 : 0, { ressort: i < n ? 'vif' : 'net' }); p.x.viser(170 - 7 + (i - (n - 1) / 2) * 20); });
  $('#v-verrou .invite').style.opacity = n ? 0 : 1; if (n) frapper(0.35);
}
function dessinerVerrou() { V.perles.forEach(p => { p.e.style.transform = `translate(${p.x.valeur}px,25px) scale(${Math.max(0, p.s.valeur)})`; }); }
function ouvrirSession() {
  const v = $('#phrase').value; if (V.ouvert) return;
  if (!v || v === 'faux') { B.sx.vitesse = 900; B.sx.viser(0); invite('refus'); $('#phrase').value = ''; perler(); frapper(-1); return; }
  V.ouvert = true; $('#phrase').blur(); montrerHorloge(false); cadrer('bureau'); frapper(2.4); B.visees(); B.aller('apps');
  APPS.forEach((a, i) => { const o = B.apps[a]; o.saut.poser(60); o.saut.viser(0, { ressort: 'vif', retard: 0.10 + i * 0.035 }); });
  setTimeout(() => { $('#phrase').value = ''; perler(); }, 300);
  V.garde?.forEach((f, i) => f.ouvrir(null, 0.16 + i * 0.09)); V.garde = null;
}
function verrouiller() {
  if (!V.ouvert) return; if (ensemble) vue(false); V.ouvert = false; V.garde = fenetres.filter(f => f.ouverte).sort((a, b) => a.e.style.zIndex - b.e.style.zIndex); B.aller('verrou'); V.garde.forEach(f => { f.p.viser(0, { ressort: 'souple' }); f.q.viser(0, { ressort: 'net' }); f.ouverte = false; }); active = null; B.visees(); invite('invite'); $('#v-verrou .invite').style.opacity = 1; cadrer('verrou'); montrerHorloge(true); frapper(-1.4);
}
async function demarrer() {
  V.ouvert = false; invite('invite'); $('#v-verrou .invite').style.opacity = 1; B.mode = ''; for (const m of Object.values(B.volets)) m.poser(0); B.l.poser(64); B.h.poser(64); B.y.poser(140); C.chiffres.forEach(m => m.poser(1)); C.y.poser(1);
  D.expo.poser(0); D.zoom.poser(0.62); D.cx.poser(0); D.cy.poser(0); D.tx.poser(0.5); D.ty.poser(-0.3); D.g[0].poser(-3.4); D.g[1].poser(0); D.b[1].poser(3); D.d[0].poser(3.4); D.d[1].poser(0);
  if (Boucle.reduits) { D.expo.poser(1); rassembler(); cadrer('verrou'); montrerHorloge(true); B.y.poser(0); B.aller('verrou'); return; }
  await attendre(120); D.expo.viser(1); D.tx.viser(0.2); D.ty.viser(-0.12);
  D.b[1].viser(0, { ressort: 'vif' }); await attendre(170); D.g[0].viser(0, { ressort: 'vif' }); await attendre(110); D.d[0].viser(0, { ressort: 'vif' }); await attendre(520); frapper(1.2); await attendre(260);
  cadrer('verrou'); await attendre(260); montrerHorloge(true); B.y.viser(0); await attendre(200); B.aller('verrou');
}

// --- Entrées --------------------------------------------------------------------------------------------------------------------
$('#cran').addEventListener('click', () => B.aller('recherche')); $('#etats').addEventListener('click', () => B.aller('reglages'));
$('#phrase').addEventListener('input', perler); $('#v-verrou').addEventListener('click', () => { if ($('#phrase').value) ouvrirSession(); else $('#phrase').focus({ preventScroll: true }); });
B.e.addEventListener('pointermove', e => { if (B.mode === 'apps' && e.pointerType === 'mouse') { const w = 72 + APPS.reduce((s, a) => s + B.apps[a].l.valeur, 0) + 8 + B.etatsL(); B.survol = point(e).x - (L / 2 - w / 2); Boucle.reveiller(B.sx); } }); B.e.addEventListener('pointerleave', () => { B.survol = null; Boucle.reveiller(B.sx); });
let glisse = null;
B.e.addEventListener('pointerdown', e => { glisse = B.mode === 'apps' ? point(e).y : null; }); addEventListener('pointerup', e => { if (glisse != null && glisse - point(e).y > 40) vue(!ensemble); glisse = null; });
$('#fond').addEventListener('pointerdown', () => { if (!V.ouvert) { if (visite.active) return; $('#phrase').value ? ouvrirSession() : $('#phrase').focus({ preventScroll: true }); } else if (B.mode !== 'apps') B.aller('apps'); else if (ensemble) vue(false); });
$('#horloge').addEventListener('pointerdown', () => {});
scene.addEventListener('pointermove', e => { if (e.pointerType === 'mouse' && !visite.active && !fenetres.some(f => f.g)) { const q = point(e); pencher(q.x, q.y); } });
let superSeul = false;
addEventListener('keydown', e => {
  if (visite.active) { if (e.key === 'Escape') visite.arreter(); return; } superSeul = e.key === 'Meta'; const k = e.key.toLowerCase(), mod = e.metaKey || e.ctrlKey;
  if (!V.ouvert) { if (k === 'enter') { if (!e.target.closest('#reglette')) ouvrirSession(); } else if (k === 'escape') { $('#phrase').value = ''; perler(); } else if (e.key.length === 1 && !mod && document.activeElement !== $('#phrase') && !(k === ' ' && e.target.closest('button'))) { e.preventDefault(); $('#phrase').focus({ preventScroll: true }); taper(e.key); } return; }
  if (k === 'escape') { B.mode !== 'apps' ? B.aller('apps') : ensemble && vue(false); }
  else if (mod && k === 'k') { e.preventDefault(); B.aller(B.mode === 'recherche' ? 'apps' : 'recherche'); } else if (mod && k === 'z') { e.preventDefault(); B.aller(B.mode === 'fil' ? 'apps' : 'fil'); } else if (mod && k === 'l') { e.preventDefault(); verrouiller(); } else if (mod && k === ',') { e.preventDefault(); B.aller('reglages'); }
  else if (B.mode === 'recherche') { if (k === 'arrowup' || k === 'arrowdown') { e.preventDefault(); R.viser(R.choix + (k === 'arrowup' ? 1 : -1)); } else if (k === 'enter') R.agir(); }
  else if (B.mode === 'fil') { if (k === 'arrowleft' || k === 'arrowright') { e.preventDefault(); F.viser(borner(F.i + (k === 'arrowright' ? 1 : -1), 0, 4)); } else if (k === 'enter' && e.target.tagName !== 'BUTTON') F.acote(); }
  else if (mod && active && k.startsWith('arrow')) { e.preventDefault(); k === 'arrowdown' ? (active.rangee ? active.ranger('') : active.reduire()) : active.ranger({ arrowleft: 'gauche', arrowright: 'droite', arrowup: 'plein' }[k]); }
  else if (mod && k === 'arrowup') vue(!ensemble);
});
addEventListener('keyup', e => { if (e.key === 'Meta' && superSeul && V.ouvert) B.aller(B.mode === 'recherche' ? 'apps' : 'recherche'); });

// --- Applications -----------------------------------------------------------------------------------------------------------------
const W = {};
const cadres = {
  ecrire: () => portrait ? { x: 22, y: 150, l: L - 44, h: Math.min(660, bas() - 200) } : { x: L / 2 - 300, y: 44, l: 680, h: bas() - 74 },
  photos: () => portrait ? { x: 14, y: 40, l: L - 28, h: 470 } : { x: 60, y: 70, l: 640, h: 440 },
  musique: () => portrait ? { x: L / 2 - 170, y: 220, l: 340, h: 440 } : { x: L - 410, y: 130, l: 336, h: 440 },
  web: () => portrait ? { x: 40, y: 180, l: L - 80, h: 440 } : { x: 110, y: 170, l: 560, h: 420 },
  fichiers: () => portrait ? { x: 24, y: 110, l: L - 48, h: 560 } : { x: L / 2 - 180, y: 96, l: 620, h: 400 },
};
const visite = { active: false };
barreGarnir();
for (const [id, g, o] of [['fichiers', fichiers], ['photos', photos, { classe: '' }], ['web', web], ['musique', musique, { classe: 'sombre' }], ['ecrire', h => documentVivant(h)]]) W[id] = new Fenetre(id, () => cadres[id](), g, o);

// --- La démo : les mêmes gestes, joués seuls ------------------------------------------------------------------------------------------
const P = { e: $('#pointeur'), x: M(900, 'souple'), y: M(400, 'souple'), a: M(1, 'vif', 0.003) };
Object.assign(visite, {
  jeton: 0,
  arreter() { this.active = false; this.jeton++; P.e.setAttribute('hidden', ''); $('#r-visite').textContent = t('visite'); },
  async jouer() {
    if (this.active) return this.arreter(); this.active = true; const mien = ++this.jeton; $('#r-visite').textContent = t('arret');
    const pas = async ms => { await attendre(ms); if (mien !== this.jeton) throw 'arret'; }, aller = async (x, y, ms = 380) => { P.x.viser(x); P.y.viser(y); await pas(ms); }, clic = async f => { P.a.viser(0.78, { ressort: 'net' }); await pas(90); P.a.viser(1); f(); }, app = a => [L / 2 - B.l.cible / 2 + B.apps[a].x + 24, H - 44];
    const tirer = (f, x, y, s) => { const x0 = P.x.valeur, y0 = P.y.valeur, d = performance.now(); return new Promise((ok, non) => { const im = m => { const p = borner((m - d) / 1000 / s / Boucle.ralenti), e = p * p * (3 - 2 * p); P.x.poser(melange(x0, x, e)); P.y.poser(melange(y0, y, e)); f(P.x.valeur, P.y.valeur, m); p < 1 ? requestAnimationFrame(im) : pas(0).then(ok, non); }; requestAnimationFrame(im); }); };
    try {
      if (envoi.en) couper(); for (const f of [...fenetres]) { if (f.jetable) f.fermer(); else { f.ouverte = false; f.p.poser(0); f.q.poser(0); f.k.poser(1); f.dx.poser(0); f.dy.poser(0); f.poserCadre(); } } ensemble = false; active = null; V.garde = null; W.ecrire.outil.aller('now'); B.visees(); lumiere.poser(100); D.heure.poser(1 / 3); G.astre.poser(1 / 3); $('#phrase').value = ''; perler();
      await demarrer(); await pas(1000);
      for (const c of 'dakar') { taper(c); await pas(120); } await pas(260); ouvrirSession(); await pas(1000);
      P.e.removeAttribute('hidden'); P.x.poser(L * 0.7); P.y.poser(H * 0.5);
      for (const a of ['photos', 'musique', 'ecrire']) { await aller(...app(a), 360); await clic(() => lancer(a)); await pas(a === 'photos' ? 620 : 520); }
      await pas(250); { const f = W.ecrire; await aller(f.x.valeur + 340, f.y.valeur + 26, 380); f.prendre(P.x.valeur, P.y.valeur); P.a.viser(0.8); await tirer((x, y, m) => f.trainer(x, y, m), P.x.valeur - 330, P.y.valeur + 120, 0.42); await tirer((x, y, m) => f.trainer(x, y, m), P.x.valeur + 420, P.y.valeur - 90, 0.34); f.lacher(); P.a.viser(1); await pas(700); f.prendre(P.x.valeur = f.x.valeur + 300, P.y.valeur = f.y.valeur + 26); P.x.cible = P.x.valeur; P.y.cible = P.y.valeur; await tirer((x, y, m) => f.trainer(x, y, m), L - 6, 330, 0.42); await pas(330); f.lacher(); await pas(700); }
      if (!W.photos.e.hidden) { activer(W.photos); await aller(W.photos.x.valeur + 320, W.photos.y.valeur + 160, 380); await clic(() => W.photos.outil.choisir(1)); await pas(1050); W.photos.outil.choisir(1); await pas(420); }
      await aller(...app('fichiers')); await clic(() => lancer('fichiers')); await pas(750); vue(true); await pas(1150); activer(W.ecrire); vue(false); await pas(600);
      P.e.setAttribute('hidden', ''); B.aller('fil'); await pas(950); for (const [i, d] of [[3, 520], [2, 900], [1, 480], [0, 650], [2, 1000]]) { F.viser(i); await pas(d); } const c = F.acote(); await pas(1300);
      B.aller('recherche'); await pas(620); for (const k of 'lumi 40') { $('#requete').value += k; R.chercher(); await pas(100); } await pas(750); R.agir(); await pas(800); c?.fermer(); lumiere.viser(100); await pas(300);
      lancerWeb(); await pas(650); envoyer(); await pas(2000); couper(); await pas(550); for (const f of [W.web, W.fichiers, W.ecrire]) { if (f.ouverte) f.reduire(); await pas(110); } await pas(450);
      B.aller('reglages'); await pas(800); soleil(0.66); await pas(1500); soleil(1); await pas(1700); B.aller('apps'); await pas(500); for (const a of ['ecrire', 'fichiers']) { lancer(a); await pas(260); } await pas(500); vue(true); await pas(1000); vue(false); await pas(450); verrouiller(); await pas(2400); this.arreter();
    } catch (e) { if (e !== 'arret') throw e; }
  },
});
function lancerWeb() { if (!W.web.ouverte) W.web.ouvrir(); else activer(W.web); }
function dessinerPointeur() { if (!P.e.hasAttribute('hidden')) P.e.style.transform = `translate(${P.x.valeur}px,${P.y.valeur}px) scale(${P.a.valeur})`; }

// --- Mise en route -------------------------------------------------------------------------------------------------------------------------
function reduire(o) { Boucle.reduits = o; $('#r-reduits').setAttribute('aria-pressed', o); if (o && W.musique.outil.joue) W.musique.outil.jouer(true); }
function traduire() {
  document.documentElement.lang = langue; heureEcrite(); barreGarnir(); for (const f of fenetres) { f.e.querySelector('.poignee .nom').textContent = f.id === 'musique' ? '' : f.titre; f.e.querySelector('.fermer').setAttribute('aria-label', `${t('fermer')} ${f.titre}`); f.outil?.textes?.(); }
  F.batir(); reglagesGarnir(); invite('invite'); $('#requete').placeholder = t('chercher'); $('#requete').setAttribute('aria-label', t('chercher')); $('#phrase').setAttribute('aria-label', t('invite'));
  for (const [i, c] of [['visite', visite.active ? 'arret' : 'visite'], ['soleil', 'rsoleil'], ['lent', 'lent'], ['reduits', 'reduits'], ['note', 'note']]) $(`#r-${i}`).textContent = t(c); $('#r-langue').textContent = langue === 'fr' ? 'English' : 'Français'; B.visees(); if (B.mode === 'recherche') R.chercher();
}
$('#r-visite').addEventListener('click', () => visite.jouer()); let etape = 1; $('#r-soleil').addEventListener('click', () => { etape = (etape + 1) % 4; soleil(etape / 3); });
$('#r-lent').addEventListener('click', e => { Boucle.ralenti = Boucle.ralenti === 1 ? 6 : 1; e.target.setAttribute('aria-pressed', Boucle.ralenti !== 1); }); $('#r-reduits').addEventListener('click', () => { reduire(!Boucle.reduits); reglagesGarnir(); }); $('#r-langue').addEventListener('click', () => { langue = langue === 'fr' ? 'en' : 'fr'; traduire(); });
const rendus = [dessinerDecor, dessinerHorloge, () => B.dessiner(), () => { for (const f of [...fenetres, ...partantes]) f.dessiner(); }, () => { if (!place.e.hidden) place.e.style.cssText = `transform:translate(${place.x.valeur}px,${place.y.valeur}px);width:${place.l.valeur}px;height:${place.h.valeur}px`; }, dessinerGoutte, () => R.dessiner(), () => F.dessiner(), dessinerReglages, dessinerVerrou, dessinerPointeur];
rendus.forEach(r => Boucle.rendus.add(r));
addEventListener('resize', () => { mesurer(); for (const f of fenetres) f.poserCadre(); barreGarnir(); B.visees(); const m = B.mode; if (m) { B.mode = ''; B.aller(m); } Boucle.reveiller(B.sx); });
setInterval(heureEcrite, 5000);
Fond.ouvrir($('#fond')); mesurer(); for (const f of fenetres) f.poserCadre();
if (matchMedia('(prefers-reduced-motion: reduce)').matches) reduire(true);
document.fonts.load('700 15px "Mona Sans"').finally(() => { traduire(); demarrer(); });
window.ABIB = { V, W, F, R, B, D, Boucle, visite, vue, soleil, taper, ouvrirSession, verrouiller, lancer, envoyer, couper, langue: l => { langue = l; traduire(); } };
}

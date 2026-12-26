// SPDX-License-Identifier: MPL-2.0
'use strict';
// --- Applications -----------------------------------------------------------------------------------------------------------------
const visite = { active: false };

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
      if (envoi.en) couper(); for (const f of [...fenetres]) { if (f.jetable) f.fermer(); else { f.ouverte = false; f.p.poser(0); f.q.poser(0); f.k.poser(1); f.dx.poser(0); f.dy.poser(0); f.poserCadre(); } } ensemble = false; active = null; V.garde = null; W.ecrire.outil.aller('now'); B.visees(); regler('lumiere', 100); regler('soleil', 33); D.heure.poser(1 / 3); G.astre.poser(1 / 3); $('#phrase').value = ''; perler();
      await demarrer(); await pas(1000);
      for (const c of 'dakar') { taper(c); await pas(120); } await pas(260); ouvrirSession(); await pas(1000);
      P.e.removeAttribute('hidden'); P.x.poser(L * 0.7); P.y.poser(H * 0.5);
      for (const a of ['photos', 'musique', 'ecrire']) { await aller(...app(a), 360); await clic(() => lancer(a)); await pas(a === 'photos' ? 620 : 520); }
      await pas(250); { const f = W.ecrire; await aller(f.x.valeur + 340, f.y.valeur + 26, 380); f.prendre(P.x.valeur, P.y.valeur); P.a.viser(0.8); await tirer((x, y, m) => f.trainer(x, y, m), P.x.valeur - 330, P.y.valeur + 120, 0.42); await tirer((x, y, m) => f.trainer(x, y, m), P.x.valeur + 420, P.y.valeur - 90, 0.34); f.lacher(); P.a.viser(1); await pas(700); f.prendre(P.x.valeur = f.x.valeur + 300, P.y.valeur = f.y.valeur + 26); P.x.cible = P.x.valeur; P.y.cible = P.y.valeur; await tirer((x, y, m) => f.trainer(x, y, m), L - 6, 330, 0.42); await pas(330); f.lacher(); await pas(650); const bt = i => [f.x.cible + f.l.cible - [96, 61, 26][i], f.y.cible + 26]; await aller(...bt(1)); await clic(() => f.ranger('plein')); await pas(700); await aller(...bt(0)); await clic(() => f.reduire()); await pas(650); await aller(...app('ecrire')); await clic(() => lancer('ecrire')); await pas(650); f.ranger('droite'); await pas(450); }
      if (!W.photos.e.hidden) { activer(W.photos); await aller(W.photos.x.valeur + 320, W.photos.y.valeur + 160, 380); await clic(() => W.photos.outil.choisir(1)); await pas(1050); W.photos.outil.choisir(1); await pas(420); }
      await aller(...app('fichiers')); await clic(() => lancer('fichiers')); await pas(750); vue(true); await pas(1150); activer(W.ecrire); vue(false); await pas(600);
      P.e.setAttribute('hidden', ''); B.aller('fil'); await pas(950); for (const [i, d] of [[3, 520], [2, 900], [1, 480], [0, 650], [2, 1000]]) { F.viser(i); await pas(d); } const c = F.acote(); await pas(1300);
      B.aller('recherche'); await pas(620); for (const k of 'lumi 40') { $('#requete').value += k; R.chercher(); await pas(100); } await pas(750); R.agir(); await pas(800); c?.fermer(); regler('lumiere', 100); await pas(300);
      lancerWeb(); await pas(650); envoyer(); await pas(2000); couper(); await pas(550); for (const f of [W.web, W.fichiers, W.ecrire]) { if (f.ouverte) f.reduire(); await pas(110); } await pas(450);
      B.aller('reglages'); await pas(800); regler('soleil', 66); await pas(1500); regler('soleil', 100); await pas(1700); B.aller('apps'); await pas(500); for (const a of ['ecrire', 'fichiers']) { lancer(a); await pas(260); } await pas(500); vue(true); await pas(1000); vue(false); await pas(450); verrouiller(); await pas(2400); this.arreter();
    } catch (e) { if (e !== 'arret') throw e; }
  },
});
function lancerWeb() { if (!W.web.ouverte) W.web.ouvrir(); else activer(W.web); }
function dessinerPointeur() { if (!P.e.hasAttribute('hidden')) P.e.style.transform = `translate(${P.x.valeur}px,${P.y.valeur}px) scale(${P.a.valeur})`; }

// --- Mise en route -------------------------------------------------------------------------------------------------------------------------
function reduire(o) { Boucle.reduits = o; Reglage.mouvement.v = o; $('#r-reduits').setAttribute('aria-pressed', o); if (o && W.musique.outil.joue) W.musique.outil.jouer(true); }
function traduire() {
  document.documentElement.lang = langue; heureEcrite(); barreGarnir(); for (const f of fenetres) { f.nommer(); f.outil?.textes?.(); }
  F.batir(); reglagesGarnir(); invite('invite'); $('#requete').placeholder = t('chercher'); $('#requete').setAttribute('aria-label', t('chercher')); $('#phrase').setAttribute('aria-label', t('invite'));
  for (const [i, c] of [['visite', visite.active ? 'arret' : 'visite'], ['soleil', 'rsoleil'], ['lent', 'lent'], ['reduits', 'reduits'], ['note', 'note']]) $(`#r-${i}`).textContent = t(c); $('#r-accueil').textContent = tr('Premier démarrage', 'First start'); $('#r-secours').textContent = tr('Secours', 'Rescue'); $('#r-langue').textContent = langue === 'fr' ? 'English' : 'Français'; B.visees(); if (B.mode === 'recherche') R.chercher();
}
$('#r-visite').addEventListener('click', () => visite.jouer()); let etape = 1; $('#r-soleil').addEventListener('click', () => { etape = (etape + 1) % 4; regler('soleil', Math.round(etape / 3 * 100)); });
$('#r-lent').addEventListener('click', e => { Boucle.ralenti = Boucle.ralenti === 1 ? 6 : 1; e.target.setAttribute('aria-pressed', Boucle.ralenti !== 1); }); $('#r-reduits').addEventListener('click', () => { regler('mouvement', !Boucle.reduits); }); $('#r-langue').addEventListener('click', () => { regler('langue', langue === 'fr' ? 'en' : 'fr'); });
$('#r-accueil').addEventListener('click', () => Accueil.lancer()); $('#r-secours').addEventListener('click', () => Secours.lancer());
const rendus = [dessinerDecor, dessinerHorloge, () => B.dessiner(), () => { for (const f of [...fenetres, ...partantes]) f.dessiner(); }, () => { if (!place.e.hidden) place.e.style.cssText = `transform:translate(${place.x.valeur}px,${place.y.valeur}px);width:${place.l.valeur}px;height:${place.h.valeur}px`; }, dessinerGoutte, () => R.dessiner(), () => F.dessiner(), dessinerReglages, dessinerVerrou, dessinerPointeur, () => Menu.dessiner(), () => Voisin.dessiner(), () => Ensemble.dessiner(), () => Avis.dessiner(), () => Pastille.dessiner(), () => Touches.dessiner()];
rendus.forEach(r => Boucle.rendus.add(r));
addEventListener('resize', () => { mesurer(); for (const f of fenetres) f.poserCadre(); barreGarnir(); B.visees(); const m = B.mode; if (m) { B.mode = ''; B.aller(m); } Boucle.reveiller(B.sx); });
setInterval(heureEcrite, 5000);
Fond.ouvrir($('#fond')); mesurer(); for (const f of fenetres) f.poserCadre();
if (matchMedia('(prefers-reduced-motion: reduce)').matches) regler('mouvement', true);
document.fonts.load('700 15px "Mona Sans"').finally(() => { traduire(); demarrer(); });
window.ABIB = { S: Reglage, regler, Echeances, Avis, Menu, Espaces, Ensemble, Reseau, Capture, FS, fenetres, ouvrirReglages, activerApp, Accueil, Secours, figer, V, W, F, R, B, D, Boucle, visite, vue, soleil, taper, ouvrirSession, verrouiller, lancer, envoyer, couper, langue: l => regler('langue', l) };

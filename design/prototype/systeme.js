// SPDX-License-Identifier: MPL-2.0
// Tout ce qui n'est ni une fenêtre ni une application : menus, Espaces, réglages, échéances, avis,
// réseau, captation, capture, extinction, raccourcis.
'use strict';
const echapper = s => String(s).replace(/[&<>"]/g, c => ({ '&': '&amp;', '<': '&lt;', '>': '&gt;', '"': '&quot;' })[c]);
const heureDe = d => d.toLocaleTimeString(langue === 'fr' ? 'fr-FR' : 'en-GB', { hour: '2-digit', minute: '2-digit' });
const bouton = (html, classe, fait) => { const b = creer('button', classe, html); b.addEventListener('click', e => { e.stopPropagation(); fait(e); }); return b; };

// --- Menus : clic secondaire, appui long, touche Menu --------------------------------------------------------
const Menu = {
  e: $('#menu'), p: M(0, 'vif', 0.003), items: [], retour: null,
  ouvrir(x, y, items) {
    this.retour ??= document.activeElement; const e = this.e; e.hidden = false;
    e.replaceChildren(...items.filter(Boolean).map(i => {
      if (i === '-') return creer('hr'); const b = bouton(`${i.ic ? tuile(i.ic) : ''}<span>${echapper(i.nom)}</span>${i.coche ? '<i class="coche"></i>' : ''}<small>${echapper(i.note ?? i.touche ?? '')}</small>`, i.grave ? 'grave' : '', () => { this.fermer(false); i.fait?.(); });
      b.setAttribute('role', 'menuitem'); b.disabled = !!i.eteint; return b;
    }));
    const l = e.offsetWidth, h = e.offsetHeight, bx = borner(x - (y > H - 100 ? l / 2 : 0), 10, L - l - 10), haut = y + h > H - 84; this.x = bx; this.y = haut ? Math.max(10, y - h) : y; e.style.transformOrigin = `${x - bx}px ${haut ? '100%' : '0'}`;
    this.p.poser(0); this.p.viser(1); e.querySelector('button:not(:disabled)')?.focus({ preventScroll: true });
  },
  get ouvert() { return !this.e.hidden && this.p.cible === 1; },
  fermer(rendre = true) { if (!this.ouvert) return; this.p.viser(0, { ressort: 'net' }); if (rendre) this.retour?.focus?.({ preventScroll: true }); this.retour = null; },
  clavier(k) { const l = [...this.e.querySelectorAll('button:not(:disabled)')], i = l.indexOf(document.activeElement); if (k === 'arrowdown' || k === 'arrowup') l.at((i + (k === 'arrowdown' ? 1 : -1)) % l.length)?.focus(); else if (k === 'escape') this.fermer(); else if (k.length === 1) l.find((b, j) => j > i && norme(b.textContent).startsWith(k))?.focus(); else return false; return true; },
  dessiner() { if (this.e.hidden) return; const p = this.p.valeur; ecrire(this.e, { transform: `translate(${this.x}px,${this.y}px) scale(${(0.86 + 0.14 * p).toFixed(3)})`, opacity: borner(p * 1.6).toFixed(3) }); if (this.p.cible === 0 && this.p.auRepos()) this.e.hidden = true; },
};
function surMenu(e, items) { e.leMenu = items; }
function demanderMenu(cible, q) { for (let e = cible; e; e = e.parentElement) if (e.leMenu) { const l = e.leMenu(q); if (l?.length) { Menu.retour = null; Menu.ouvrir(q.x, q.y, l); } return true; } return false; }
scene.addEventListener('contextmenu', e => { if (!V.ouvert || visite.active || e.target.matches('input')) return; e.preventDefault(); const r = e.target.getBoundingClientRect(), s = scene.getBoundingClientRect(); demanderMenu(e.target, e.clientX || e.clientY ? point(e) : { x: (r.left - s.left) / echelle + 20, y: (r.top - s.top) / echelle + 20 }); });
{ let long = 0, dep = null; scene.addEventListener('pointerdown', e => { if (Menu.ouvert && !e.target.closest('#menu')) Menu.fermer(); if (e.pointerType !== 'touch') return; dep = point(e); const c = e.target; long = setTimeout(() => V.ouvert && demanderMenu(c, dep), 520); }, true); addEventListener('pointermove', e => { if (dep && Math.hypot(point(e).x - dep.x, point(e).y - dep.y) > 9) clearTimeout(long); }); addEventListener('pointerup', () => clearTimeout(long)); }

const menuFenetre = f => [
  { nom: tr('Réduire', 'Minimise'), touche: 'Super ↓', fait: () => f.reduire() },
  { nom: f.rangee === 'plein' ? tr('Rétablir la taille', 'Restore size') : tr('Agrandir', 'Maximise'), touche: 'Super ↑', fait: () => f.ranger(f.rangee === 'plein' ? '' : 'plein') },
  { nom: f.rangee === 'ecran' ? tr('Quitter le plein écran', 'Leave full screen') : tr('Plein écran', 'Full screen'), touche: 'F11', fait: () => f.ranger(f.rangee === 'ecran' ? '' : 'ecran') },
  '-', { nom: tr('Moitié gauche', 'Left half'), touche: 'Super ←', fait: () => f.ranger('gauche', true) }, { nom: tr('Moitié droite', 'Right half'), touche: 'Super →', fait: () => f.ranger('droite', true) },
  '-', ...Espaces.noms.map((_, i) => i !== f.espace && { nom: `${tr('Envoyer vers', 'Move to')} ${Espaces.nom(i)}`, fait: () => { f.espace = i; allerEspace(i); } }), { nom: tr('Envoyer vers un nouvel Espace', 'Move to a new Space'), fait: () => { f.espace = Espaces.noms.push('') - 1; allerEspace(f.espace); } },
  '-', { nom: t('fermer'), touche: 'Alt F4', fait: () => f.fermer() },
];
const menuApp = a => {
  if (a === 'plus') return B.reste.map(b => ({ nom: nomApp(b), ic: b, fait: () => lancer(b) })); const l = deApp(a), epingle = EPINGLES.includes(a);
  return [...(l.length > 1 ? [...l.map(f => ({ nom: f.titre, coche: f === active, fait: () => activer(f) })), '-'] : []), !l.length && { nom: tr('Ouvrir', 'Open'), fait: () => lancer(a) },
    a === 'ecrire' && { nom: tr('Nouveau document', 'New document'), fait: () => ouvrirTexte({ nom: tr('Sans titre', 'Untitled'), contenu: '' }) },
    { nom: Reseau.coupes.has(a) ? tr('Rendre le réseau', 'Give network back') : tr('Couper le réseau', 'Cut network'), fait: () => Reseau.couper(a, !Reseau.coupes.has(a)) }, { nom: tr('Ce qui sort', 'What goes out'), fait: () => B.aller('sort') },
    { nom: epingle ? tr('Retirer de la Barre', 'Unpin') : tr('Garder dans la Barre', 'Keep in the Bar'), eteint: epingle && EPINGLES.length < 2, fait: () => { epingle ? EPINGLES.splice(EPINGLES.indexOf(a), 1) : EPINGLES.push(a); B.visees(); } },
    l.length > 0 && '-', l.length > 0 && { nom: l.length > 1 ? tr(`Fermer les ${l.length} fenêtres`, `Close ${l.length} windows`) : t('fermer'), fait: () => l.forEach(f => f.fermer()) }].filter(Boolean);
};
surMenu($('#fond'), () => [{ nom: tr('Nouvelle recherche', 'New search'), touche: 'Super', fait: () => B.aller('recherche') }, { nom: tr('Toutes les fenêtres', 'All windows'), touche: 'Super Tab', eteint: !visibles().length, fait: () => vue(true) }, { nom: tr('Tout réduire', 'Minimise all'), touche: 'Super D', eteint: !visibles().length, fait: toutReduire }, '-', { nom: tr('Déplacer le soleil', 'Move the sun'), fait: () => B.aller('reglages') }, { nom: tr('Apparence', 'Appearance'), fait: () => ouvrirReglages('apparence') }, { nom: tr('Écrans', 'Displays'), fait: () => ouvrirReglages('ecran') }]);
surMenu($('#etats'), () => [{ nom: tr('Échéances en cours', 'Running timers'), touche: 'Super T', fait: () => B.aller('echeances') }, { nom: tr('Avis et agenda', 'Notices and calendar'), touche: 'Super N', fait: () => B.aller('avis') }, { nom: tr('Tous les réglages', 'All settings'), fait: () => ouvrirReglages() }]);

let retablir = null;
function toutReduire() { const l = visibles(); if (l.length) { retablir = l; l.forEach(f => f.reduire()); } else if (retablir) { retablir.filter(f => f.reduite).forEach(f => f.ouvrir()); retablir = null; } }

// --- Fenêtre voisine : après une moitié, l'autre se choisit au clavier (BUR-002) --------------------------------
const Voisin = {
  e: $('#voisin'), p: M(0, 'vif', 0.003),
  proposer(f, cote) { const l = fenetres.filter(g => g !== f && (g.ouverte && g.espace === Espaces.i || g.reduite)); if (!l.length || visibles().some(g => g !== f && g.rangee === cote) || visite.active) return; const r = placeDe(cote); this.r = r; this.e.hidden = false; ecrire(this.e, { width: `${r.l}px`, height: `${r.h}px` }); this.e.replaceChildren(creer('p', '', tr('À côté ?', 'Next to it?')), ...l.map(g => bouton(`${tuile(g.app)}<span>${echapper(g.titre)}</span>`, '', () => { this.fermer(); activer(g); g.ranger(cote); }))); this.p.poser(0); this.p.viser(1); this.e.querySelector('button').focus({ preventScroll: true }); },
  fermer() { if (!this.e.hidden) this.p.viser(0, { ressort: 'net' }); },
  dessiner() { if (this.e.hidden) return; const p = this.p.valeur; ecrire(this.e, { transform: `translate(${this.r.x}px,${this.r.y}px) scale(${(0.94 + 0.06 * p).toFixed(3)})`, opacity: borner(p).toFixed(3) }); if (this.p.cible === 0 && this.p.auRepos()) this.e.hidden = true; },
};
$('#voisin').addEventListener('pointerdown', e => { if (e.target === $('#voisin')) Voisin.fermer(); });

// --- Espaces et vue d'ensemble ------------------------------------------------------------------------------------
function allerEspace(i) {
  if (i < 0 || i >= Espaces.noms.length || i === Espaces.i) return; const avant = Espaces.i; Espaces.i = i; Espaces.x.viser(i); D.tx.vitesse += (avant - i) * 0.8; D.tx.viser(D.tx.cible); active = suivante(); B.visees();
  setTimeout(() => { for (let k = Espaces.noms.length - 1; k > 0; k--) if (k !== Espaces.i && !Espaces.noms[k] && !fenetres.some(f => (f.ouverte || f.reduite) && f.espace === k)) { Espaces.noms.splice(k, 1); for (const f of fenetres) if (f.espace > k) f.espace--; if (Espaces.i > k) { Espaces.i--; Espaces.x.poser(Espaces.i); } } Ensemble.garnir(); }, 900); Ensemble.garnir();
}
const Ensemble = {
  e: $('#espaces'), p: M(0, 'souple', 0.003), filtre: '', choix: 0,
  montrer(oui) { this.filtre = ''; this.p.viser(oui ? 1 : 0); if (oui) { this.e.hidden = false; this.choix = 0; this.garnir(); } $('#fenetres').classList.toggle('ensemble', oui); this.marquer(); },
  garnir() { if (this.e.hidden) return; this.e.replaceChildren(...Espaces.noms.map((_, i) => { const n = fenetres.filter(f => f.ouverte && f.espace === i).length, b = bouton(`<b>${echapper(Espaces.nom(i))}</b><span>${n ? tr(`${n} fenêtre${n > 1 ? 's' : ''}`, `${n} window${n > 1 ? 's' : ''}`) : tr('vide', 'empty')}</span>`, i === Espaces.i ? 'ici' : '', () => { vue(false); allerEspace(i); }); b.addEventListener('dblclick', () => this.renommer(i, b)); surMenu(b, () => [{ nom: tr('Renommer', 'Rename'), fait: () => this.renommer(i, b) }]); return b; }), bouton('<b>+</b>', 'plus', () => { Espaces.noms.push(''); vue(false); allerEspace(Espaces.noms.length - 1); })); this.e.lastChild.setAttribute('aria-label', tr('Nouvel Espace', 'New Space')); },
  renommer(i, b) { const c = creer('input'); c.value = Espaces.nom(i); b.replaceChildren(c); c.focus(); c.select(); const fin = () => { Espaces.noms[i] = c.value.trim(); this.garnir(); }; c.addEventListener('blur', fin, { once: true }); c.addEventListener('keydown', e => { e.stopPropagation(); if (e.key === 'Enter') c.blur(); }); },
  liste() { const l = visibles(); return this.filtre ? l.filter(f => norme(f.titre).includes(this.filtre)) : l; },
  marquer() { const l = this.liste(); for (const f of fenetres) { f.e.classList.toggle('vise', ensemble && l[this.choix] === f); f.e.classList.toggle('hors', ensemble && !l.includes(f)); } },
  clavier(k) { const l = this.liste(); if (k === 'arrowright' || k === 'arrowdown' || k === 'tab') this.choix = (this.choix + 1) % (l.length || 1); else if (k === 'arrowleft' || k === 'arrowup') this.choix = (this.choix - 1 + l.length) % (l.length || 1); else if (k === 'enter') { const f = l[this.choix]; vue(false); if (f) activer(f); } else if (k === 'escape') vue(false); else if (k === 'backspace') { this.filtre = this.filtre.slice(0, -1); this.choix = 0; } else if (k.length === 1) { this.filtre += k; this.choix = 0; } else return false; this.marquer(); return true; },
  dessiner() { if (this.e.hidden) return; const p = this.p.valeur; ecrire(this.e, { transform: `translate(-50%,${((1 - p) * -90).toFixed(1)}px)`, opacity: borner(p).toFixed(3) }); if (this.p.cible === 0 && this.p.auRepos()) this.e.hidden = true; },
};

// --- Réglages : une seule source pour la Recherche, la Barre, la fenêtre et les échéances (REG-001) ---------------
const Reglage = {};
const RUBRIQUES = [['reseau', 'Réseau', 'Network'], ['ecran', 'Écran', 'Display'], ['son', 'Son', 'Sound'], ['imprimantes', 'Imprimantes', 'Printers'], ['clavier', 'Clavier et langues', 'Keyboard and languages'], ['energie', 'Énergie', 'Power'], ['avis', 'Avis', 'Notices'], ['apparence', 'Apparence', 'Appearance'], ['acces', 'Accessibilité', 'Accessibility'], ['applis', 'Applications et accès', 'Apps and access'], ['comptes', 'Comptes', 'Accounts'], ['stockage', 'Stockage et Fil', 'Storage and Thread'], ['maj', 'Mises à jour', 'Updates'], ['assistant', 'Assistant', 'Assistant'], ['machine', 'Cette machine', 'This machine']];
const Journal = []; // Fil du système : chaque réglage changé, annulable
function regl(id, rub, fr, en, v, o = {}) { Reglage[id] = { id, rub, fr, en, v, defaut: v, type: typeof v === 'boolean' ? 'bascule' : typeof v === 'number' ? 'jauge' : 'choix', min: 0, max: 100, unite: ' %', mots: '', temps: true, ...o }; }
const nomR = r => tr(r.fr, r.en), valR = (r, v = r.v) => r.type === 'bascule' ? (v ? tr('oui', 'on') : tr('non', 'off')) : r.type === 'jauge' ? `${Math.round(v)}${r.unite}` : (r.options.find(o => o[0] === v) ?? [0, v, v])[langue === 'fr' ? 1 : 2];
function regler(id, v, { source = '', muet } = {}) {
  const r = Reglage[id]; if (!r || r.v === v) return; const avant = r.v; r.v = v; if (!source) Echeances.annuler(id);
  if (!muet) { const d = Journal[0]; if (d?.id === id && Date.now() - d.quand < 4000) d.apres = v; else Journal.unshift({ id, avant, apres: v, quand: Date.now(), source }); Journal.length = Math.min(Journal.length, 40); }
  r.appliquer?.(v, avant); for (const f of observateurs) f(id);
}
const observateurs = new Set();

regl('wifi', 'reseau', 'Wi-Fi', 'Wi-Fi', true, { mots: 'wifi internet connexion reseau network', appliquer: () => { window.reseauCoupe = !Reglage.wifi.v; if (envoi.en && !Reglage.wifi.v) couper(); etatsGarnir(); } });
regl('bluetooth', 'reseau', 'Bluetooth', 'Bluetooth', false, { mots: 'casque souris appairer sans fil headset' });
regl('avion', 'reseau', 'Mode avion', 'Aeroplane mode', false, { mots: 'avion vol airplane flight', appliquer: v => { regler('wifi', !v, { source: 'avion' }); regler('bluetooth', false, { source: 'avion' }); } });
regl('mac', 'reseau', 'Adresse aléatoire par réseau', 'Random address per network', true, { mots: 'mac adresse vie privee privacy', temps: false });
regl('dns', 'reseau', 'Noms de domaine chiffrés', 'Encrypted domain names', 'non', { options: [['non', 'fournis par le réseau', 'from the network'], ['quad9', 'Quad9', 'Quad9'], ['cloudflare', 'Cloudflare', 'Cloudflare']], mots: 'dns serveur noms prive' });
regl('lumiere', 'ecran', 'Lumière', 'Brightness', 100, { min: 10, mots: 'luminosite luminosité lumiere brightness ecran clarte', appliquer: v => lumiere.viser(v) });
regl('chaude', 'ecran', 'Lumière chaude le soir', 'Warm light in the evening', false, { mots: 'nuit chaude orange night bleue', appliquer: v => $('#scene').classList.toggle('chaude', v) });
regl('echelle', 'ecran', 'Taille de l\'affichage', 'Display scale', '100', { options: [['100', '100 %', '100%'], ['125', '125 %', '125%'], ['150', '150 %', '150%'], ['200', '200 %', '200%']], risque: true, mots: 'echelle zoom resolution dpi grand' });
regl('presentation', 'ecran', 'Présentation', 'Presentation', false, { mots: 'projecteur videoprojecteur miroir expose diapositive', appliquer: v => { regler('silence', v, { source: 'presentation' }); if (v) Avis.envoyer({ app: 'reglage', titre: tr('Présentation en cours', 'Presenting'), texte: tr('Avis masqués, veille suspendue.', 'Notices hidden, sleep suspended.'), niveau: 'discret' }); } });
regl('son', 'son', 'Son', 'Volume', 60, { mots: 'volume haut-parleur bruit sound audio', appliquer: v => son.viser(v) });
for (const [id, fr, en] of [['musique', 'Musique', 'Music'], ['web', 'Web', 'Web']]) regl(`son-${id}`, 'son', `Son de ${fr}`, `${en} volume`, 100, { mots: `volume application ${fr} ${en}` });
regl('sortie', 'son', 'Sortie du son', 'Sound output', 'interne', { options: [['interne', 'Haut-parleurs', 'Speakers'], ['casque', 'Casque', 'Headphones'], ['hdmi', 'Écran HDMI', 'HDMI display']], mots: 'casque haut-parleur enceinte output' });
regl('micro', 'son', 'Micro autorisé', 'Microphone allowed', true, { mots: 'micro microphone voix appel mute' });
regl('camera', 'son', 'Caméra autorisée', 'Camera allowed', true, { mots: 'camera webcam video' });
regl('sonsysteme', 'son', 'Sons d\'ABIB', 'ABIB sounds', true, { mots: 'bip alerte sons systeme' });
regl('imprimante', 'imprimantes', 'Imprimante par défaut', 'Default printer', 'biblio', { options: [['biblio', 'Bibliothèque UCAD', 'UCAD library'], ['maison', 'Maison', 'Home']], mots: 'imprimer print papier scanner' });
regl('recto', 'imprimantes', 'Recto verso', 'Two-sided', true, { mots: 'recto verso duplex papier' });
regl('agencement', 'clavier', 'Clavier', 'Keyboard', 'azerty', { options: [['azerty', 'Français AZERTY', 'French AZERTY'], ['qwerty', 'Anglais QWERTY', 'English QWERTY'], ['intl', 'QWERTY avec accents', 'QWERTY with accents']], risque: true, mots: 'clavier azerty qwerty touches layout', appliquer: () => Pastille.dire(valR(Reglage.agencement)) });
regl('langue', 'clavier', 'Langue', 'Language', 'fr', { options: [['fr', 'Français', 'French'], ['en', 'English', 'English']], temps: false, mots: 'langue francais anglais english language', appliquer: v => { langue = v; traduire(); } });
regl('pressepapiers', 'clavier', 'Garder ce que je copie', 'Keep what I copy', false, { mots: 'presse-papiers clipboard historique coller copie' });
regl('ecranclavier', 'clavier', 'Clavier à l\'écran', 'On-screen keyboard', false, { mots: 'tactile touch virtuel osk', appliquer: v => Touches.montrer(v) });
regl('tapoter', 'clavier', 'Toucher pour cliquer', 'Tap to click', true, { mots: 'pave tactile touchpad trackpad' });
regl('naturel', 'clavier', 'Défilement inversé', 'Natural scrolling', true, { mots: 'defilement scroll molette sens' });
regl('profil', 'energie', 'Profil', 'Profile', 'equilibre', { options: [['economie', 'Économie', 'Saver'], ['equilibre', 'Équilibré', 'Balanced'], ['performance', 'Performance', 'Performance']], mots: 'energie batterie vitesse performance economie', appliquer: v => { finesse = v === 'economie' ? 0.4 : 0.7; } });
regl('veille', 'energie', 'Mise en veille après', 'Sleep after', '10', { options: [['5', '5 min', '5 min'], ['10', '10 min', '10 min'], ['30', '30 min', '30 min'], ['0', 'jamais', 'never']], mots: 'veille sommeil eteindre ecran sleep' });
regl('charge', 'energie', 'Limiter la charge à 80 %', 'Limit charge to 80%', false, { mots: 'batterie charge usure limite' });
regl('silence', 'avis', 'Ne pas déranger', 'Do not disturb', false, { mots: 'silence deranger focus calme notification', appliquer: () => etatsGarnir() });
regl('secretavis', 'avis', 'Cacher le contenu au verrou', 'Hide content when locked', true, { mots: 'prive verrou contenu lock' });
regl('soleil', 'apparence', 'Heure du bureau', 'Desktop time', 33, { unite: ' %', mots: 'soleil theme sombre clair nuit jour dark light', appliquer: v => soleil(v / 100) });
regl('barrehaut', 'apparence', 'Taille du texte', 'Text size', '100', { options: [['90', 'petite', 'small'], ['100', 'normale', 'normal'], ['115', 'grande', 'large'], ['130', 'très grande', 'very large']], mots: 'texte police gros lettres font lisible', appliquer: v => { document.documentElement.style.setProperty('--texte', v / 100); for (const f of fenetres) if (f.outil?.large) f.outil.large = 0; } });
regl('vivant', 'apparence', 'Le décor suit le pointeur', 'Backdrop follows the pointer', true, { mots: 'fond ecran decor parallaxe wallpaper' });
regl('mouvement', 'acces', 'Moins de mouvement', 'Less motion', false, { mots: 'animation mouvement vertige reduire', appliquer: v => reduire(v) });
regl('contraste', 'acces', 'Contraste élevé', 'High contrast', false, { mots: 'contraste lisible vue malvoyant', appliquer: v => document.documentElement.classList.toggle('contraste', v) });
regl('lecteur', 'acces', 'Lecteur d\'écran', 'Screen reader', false, { mots: 'orca voix aveugle lecture', touche: 'Super Alt S', appliquer: v => Pastille.dire(tr(`Lecteur d'écran ${v ? 'en marche' : 'arrêté'}`, `Screen reader ${v ? 'on' : 'off'}`)) });
regl('touchescollantes', 'acces', 'Touches l\'une après l\'autre', 'Sticky keys', false, { mots: 'collantes touches une main sticky' });
regl('grospointeur', 'acces', 'Grand pointeur', 'Large pointer', false, { mots: 'souris curseur pointeur grand', appliquer: v => $('#scene').classList.toggle('grospointeur', v) });
regl('fil', 'stockage', 'Garder l\'histoire de mes fichiers', 'Keep my files\' history', true, { mots: 'fil historique versions annuler' });
regl('majauto', 'maj', 'Préparer les versions en arrière-plan', 'Prepare versions in the background', true, { mots: 'mise a jour version update' });
regl('assistant', 'assistant', 'Modèle local', 'Local model', false, { temps: false, mots: 'ia intelligence assistant modele ai' });
const nuitLa = () => Reglage.soleil.v > 60;

// --- Pastille : une phrase brève au centre, jamais une fenêtre -------------------------------------------------------
const Pastille = { p: M(0, 'vif', 0.003), n: 0, dire(texte) { this.e ??= $('#scene').appendChild(creer('div', 'pastille')); this.e.textContent = texte; this.p.viser(1); clearTimeout(this.n); this.n = setTimeout(() => this.p.viser(0, { ressort: 'souple' }), 1500); }, dessiner() { if (!this.e) return; const p = this.p.valeur; ecrire(this.e, { visibility: p < 0.01 ? 'hidden' : 'visible', opacity: borner(p).toFixed(3), transform: `translate(-50%,${((1 - p) * 26).toFixed(1)}px) scale(${(0.9 + 0.1 * p).toFixed(3)})` }); } };

// --- Échéances : changer « pour un moment » ---------------------------------------------------------------------------
const Echeances = {
  l: new Map(),
  choix() { const d = new Date(), soir = new Date(d); soir.setHours(d.getHours() < 17 ? 18 : 23, d.getHours() < 17 ? 0 : 59, 0, 0); const demain = new Date(d); demain.setDate(d.getDate() + 1); demain.setHours(7, 0, 0, 0); return [[tr('15 minutes', '15 minutes'), +d + 9e5], [tr('1 heure', '1 hour'), +d + 36e5], [tr(`jusqu'à ${heureDe(soir)}`, `until ${heureDe(soir)}`), +soir], [tr('jusqu\'à demain, 7:00', 'until tomorrow, 07:00'), +demain], [tr('jusqu\'à la déconnexion', 'until I log out'), Infinity]]; },
  demander(id, v = null, x = L / 2, y = H - 120) { const r = Reglage[id]; if (!r?.temps) return; const neuve = v ?? (r.type === 'bascule' ? !r.v : r.v); setTimeout(() => Menu.ouvrir(x, y, [{ nom: `${nomR(r)} : ${valR(r, neuve)}`, eteint: true }, '-', ...this.choix().map(([n, f]) => ({ nom: n, fait: () => this.poser(id, neuve, f) }))]), 0); },
  poser(id, v, fin) { const avant = this.l.get(id)?.avant ?? Reglage[id].v; regler(id, v, { source: 'echeance' }); this.l.set(id, { avant, fin, n: isFinite(fin) ? setTimeout(() => this.rendre(id, true), Math.min(fin - Date.now(), 2 ** 31 - 1)) : 0 }); this.dire(); },
  annuler(id) { const e = this.l.get(id); if (e) { clearTimeout(e.n); this.l.delete(id); this.dire(); } },
  rendre(id, seule) { const e = this.l.get(id); if (!e) return; clearTimeout(e.n); this.l.delete(id); regler(id, e.avant, { source: 'retour' }); this.dire(); if (seule) Pastille.dire(tr(`${nomR(Reglage[id])} : ${valR(Reglage[id])}`, `${nomR(Reglage[id])}: ${valR(Reglage[id])}`)); },
  fin(id) { const f = this.l.get(id)?.fin; return f == null ? '' : isFinite(f) ? tr(`fin ${heureDe(new Date(f))}`, `ends ${heureDe(new Date(f))}`) : tr('fin de session', 'end of session'); },
  dire() { etatsGarnir(); for (const f of observateurs) f(''); if (B.mode === 'echeances') this.garnir(); },
  garnir() { const l = [...this.l]; VOLETS.echeances.e.replaceChildren(creer('h2', '', tr('Pour un moment', 'For a while')), ...(l.length ? l.map(([id, e]) => { const r = Reglage[id], d = creer('div', 'rang hachure', `<div><b>${nomR(r)} : ${valR(r)}</b><span>${this.fin(id)}, ${tr('puis', 'then')} ${valR(r, e.avant)}</span></div>`); d.append(bouton(tr('Garder', 'Keep'), 'petit', () => { this.annuler(id); this.garnir(); }), bouton(tr('Rétablir', 'Restore'), 'petit plein', () => { this.rendre(id); this.garnir(); })); return d; }) : [creer('p', 'vide', tr('Rien de provisoire. Un clic droit sur un réglage le change pour un temps.', 'Nothing temporary. Right-click a setting to change it for a while.'))])); B.redimensionner(Math.min(560, L - 24), 96 + Math.max(1, l.length) * 72); },
};
ajouterVolet('echeances', { dims: () => [Math.min(560, L - 24), 96 + Math.max(1, Echeances.l.size) * 72], entrer: () => Echeances.garnir() });

// --- Avis -------------------------------------------------------------------------------------------------------------------
const Avis = {
  liste: [], bulles: [], muets: new Set(),
  envoyer({ app, titre, texte = '', niveau = 'normal', actions = [], annuler }) {
    const recent = this.liste.find(a => a.app === app && Date.now() - a.quand < 6e4 && !a.actions.length && niveau === 'normal'); let a = { app, titre, texte, niveau, actions: annuler ? [{ nom: tr('Annuler', 'Undo'), fait: annuler }] : actions, quand: Date.now(), n: 1 };
    if (recent && !a.actions.length) { Object.assign(recent, { n: recent.n + 1, titre: a.titre, texte: a.texte, quand: a.quand }); a = recent; } else this.liste.unshift(a); this.liste.length = Math.min(this.liste.length, 30); etatsGarnir(); if (B.mode === 'avis') Agenda.garnir();
    if (niveau === 'discret' || (this.muets.has(app) && niveau !== 'important') || B.mode === 'avis' || (Reglage.silence.v && niveau !== 'important') || visite.active || !V.ouvert) return a;
    let b = this.bulles.find(q => q.a === a); if (!b) { b = { a, e: $('#avis').appendChild(creer('div', 'bulle')), x: M(420, 'vif'), y: M(0, 'vif') }; this.bulles.push(b); }
    b.e.innerHTML = `${tuile(app)}<div><b>${echapper(a.titre)}${a.n > 1 ? ` <i>${a.n}</i>` : ''}</b><span>${echapper(a.texte)}</span></div>`; const zone = b.e.appendChild(creer('div', 'gestes')); for (const x of a.actions) zone.append(bouton(echapper(x.nom), 'petit', () => { x.fait(); this.partir(b); this.oublier(a); })); zone.append(bouton('<svg viewBox="0 0 10 10"><path d="M1 1l8 8M9 1L1 9"/></svg>', 'croix', () => this.partir(b))); zone.lastChild.setAttribute('aria-label', t('fermer'));
    surMenu(b.e, () => [{ nom: tr(`Couper les avis de ${nomApp(app)}`, `Mute ${nomApp(app)}`), fait: () => { this.muets.add(app); this.partir(b); } }, { nom: tr('Ne pas déranger pendant 1 heure', 'Do not disturb for 1 hour'), fait: () => Echeances.poser('silence', true, Date.now() + 36e5) }]);
    b.x.viser(0); clearTimeout(b.n); if (niveau !== 'important') { const part = () => { b.n = setTimeout(() => this.partir(b), annuler ? 10000 : 6000); }; part(); b.e.onpointerenter = () => clearTimeout(b.n); b.e.onpointerleave = part; } this.placer(); return a;
  },
  partir(b) { b.x.viser(440, { ressort: 'souple' }); b.part = true; clearTimeout(b.n); setTimeout(() => { b.e.remove(); this.bulles = this.bulles.filter(q => q !== b); this.placer(); }, 420); },
  oublier(a) { this.liste = this.liste.filter(q => q !== a); etatsGarnir(); if (B.mode === 'avis') Agenda.garnir(); },
  placer() { let y = 0; for (const b of [...this.bulles].reverse()) if (!b.part) { b.y.viser(-y); y += b.e.offsetHeight + 10; } },
  dessiner() { for (const b of this.bulles) ecrire(b.e, { transform: `translate(${b.x.valeur.toFixed(1)}px,${b.y.valeur.toFixed(1)}px)` }); },
};
const Agenda = {
  mois: 0,
  garnir() {
    const v = VOLETS.avis.e, d = new Date(), m = new Date(d.getFullYear(), d.getMonth() + this.mois, 1), lc = langue === 'fr' ? 'fr-FR' : 'en-GB', vide = (m.getDay() + 6) % 7, n = new Date(m.getFullYear(), m.getMonth() + 1, 0).getDate();
    const g = creer('div', 'agenda'), tete = g.appendChild(creer('div', 'tete-a', `<b>${m.toLocaleDateString(lc, { month: 'long', year: 'numeric' })}</b>`)); tete.append(bouton('‹', 'fleche', () => { this.mois--; this.garnir(); }), bouton('›', 'fleche', () => { this.mois++; this.garnir(); }));
    g.append(creer('div', 'jours', `${[...Array(7)].map((_, i) => `<i>${new Date(2024, 0, i + 1).toLocaleDateString(lc, { weekday: 'narrow' })}</i>`).join('')}${'<span></span>'.repeat(vide)}${[...Array(n)].map((_, i) => `<span class="${!this.mois && i + 1 === d.getDate() ? 'ici' : ''}">${i + 1}</span>`).join('')}`));
    const c = creer('div', 'recus'), l = Avis.liste, h = c.appendChild(creer('div', 'tete-a', `<b>${tr('Avis', 'Notices')}</b>`)); if (l.length) h.append(bouton(tr('Tout effacer', 'Clear all'), 'petit', () => { Avis.liste = []; etatsGarnir(); this.garnir(); }));
    const z2 = c.appendChild(creer('div', 'defile')); if (!l.length) z2.append(creer('p', 'vide', tr('Rien à lire.', 'Nothing to read.'))); for (const a of l) { const r = z2.appendChild(creer('div', 'rang', `${tuile(a.app)}<div><b>${echapper(a.titre)}${a.n > 1 ? ` <i>${a.n}</i>` : ''}</b><span>${echapper(a.texte)} ${heureDe(new Date(a.quand))}</span></div>`)); for (const x of a.actions) r.append(bouton(echapper(x.nom), 'petit', () => { x.fait(); Avis.oublier(a); })); r.append(bouton('<svg viewBox="0 0 10 10"><path d="M1 1l8 8M9 1L1 9"/></svg>', 'croix', () => Avis.oublier(a))); r.lastChild.setAttribute('aria-label', tr('Effacer', 'Clear')); }
    v.replaceChildren(g, c);
  },
};
ajouterVolet('avis', { dims: () => portrait ? [L - 24, 640] : [760, 336], entrer() { for (const b of [...Avis.bulles]) Avis.partir(b); Agenda.mois = 0; Agenda.garnir(); } });

// --- Réseau et Témoin --------------------------------------------------------------------------------------------------------
const Reseau = {
  coupes: new Map(), actuel: 'UCAD', liste: [['UCAD', 3, 'ent'], ['Orange-4F2A', 3, 'su'], ['Bibliothèque', 2, 'libre'], ['Atelier Sandaga', 2, 'cle'], ['iPhone de Fatou', 1, 'cle']], sorties: [['web', 'depot.ucad.example', 3400, 2], ['web', 'fonts.example', 48, 6], ['musique', 'radio.example', 12, 31], ['fichiers', () => tr('Système : noms de domaine', 'System: domain names'), 6, 1]], tout: null,
  couper(a, oui, fin) { if (oui) { this.coupes.set(a, fin ?? null); if (a === 'web' && envoi.en) couper(); } else this.coupes.delete(a); Pastille.dire(oui ? tr(`${nomApp(a)} : réseau coupé`, `${nomApp(a)}: network cut`) : tr(`${nomApp(a)} : réseau rendu`, `${nomApp(a)}: network back`)); B.apps[a]?.e.classList.toggle('coupee', oui); if (B.mode === 'sort') this.garnirSort(); },
  toutCouper() { if (this.tout) { const g = this.tout; this.tout = null; for (const [k, v] of Object.entries(g)) regler(k, v, { source: 'tout' }); Pastille.dire(tr('Réseau, micro et caméra rétablis', 'Network, microphone and camera back')); } else { this.tout = { wifi: Reglage.wifi.v, micro: Reglage.micro.v, camera: Reglage.camera.v }; for (const k of Object.keys(this.tout)) regler(k, false, { source: 'tout' }); Pastille.dire(tr('Tout est coupé : réseau, micro, caméra', 'All cut: network, microphone, camera')); } etatsGarnir(); },
  garnirSort() {
    const v = VOLETS.sort.e, o = t('ko'); v.replaceChildren(creer('h2', '', tr('Ce qui sort de l\'ordinateur', 'What leaves the computer')));
    for (const a of [...new Set(this.sorties.map(s => s[0]))]) { const c = this.coupes.has(a), l = this.sorties.filter(s => s[0] === a), r = v.appendChild(creer('div', `rang ${c ? 'coupe' : ''}`, `${tuile(a)}<div><b>${nomApp(a)}</b><span>${c ? tr('réseau coupé', 'network cut') : l.map(s => `${typeof s[1] === 'function' ? s[1]() : s[1]}, ${t('ko', s[2])}`).join(' · ')}</span></div>`)); r.append(bouton(c ? tr('Rendre', 'Give back') : tr('Couper', 'Cut'), `petit ${c ? 'plein' : 'bleu'}`, () => this.couper(a, !c))); surMenu(r, () => Echeances.choix().map(([n, f]) => ({ nom: tr(`Couper ${n}`, `Cut ${n}`), fait: () => { this.couper(a, true, f); if (isFinite(f)) setTimeout(() => this.couper(a, false), Math.min(f - Date.now(), 2 ** 31 - 1)); } }))); }
    const p = v.appendChild(creer('div', 'pied', `<span>${tr('Le contenu et l\'onglet ne sont pas visibles d\'ici.', 'Content and browser tab cannot be seen from here.')}</span>`)); p.append(bouton(this.tout ? tr('Tout rétablir', 'Restore all') : tr('Tout couper', 'Cut everything'), 'petit bleu', () => { this.toutCouper(); this.garnirSort(); }));
  },
  garnirListe(demande) {
    const v = VOLETS.reseaux.e; v.replaceChildren(creer('h2', '', 'Wi-Fi')); if (!Reglage.wifi.v) { v.append(creer('p', 'vide', tr('Le Wi-Fi est coupé.', 'Wi-Fi is off.')), bouton(tr('L\'allumer', 'Turn it on'), 'petit plein', () => { regler('wifi', true); this.garnirListe(); })); return; }
    for (const [n, f, s] of this.liste) {
      const ici = n === this.actuel, r = v.appendChild(creer('div', `rang ${ici ? 'ici' : ''}`, `<svg class="force" viewBox="0 0 24 18">${[0, 1, 2].map(i => `<rect x="${i * 8}" y="${12 - i * 6}" width="5" height="${6 + i * 6}" rx="2" opacity="${i < f ? 1 : 0.25}"/>`).join('')}</svg><div><b>${n}</b><span>${ici ? tr('connecté', 'connected') : { ent: tr('entreprise', 'enterprise'), su: tr('connu', 'known'), cle: tr('mot de passe', 'password'), libre: tr('ouvert, page d\'accueil', 'open, sign-in page') }[s]}</span></div>`));
      if (demande === n) { const c = creer('input'); c.type = 'password'; c.placeholder = tr('Mot de passe', 'Password'); c.setAttribute('aria-label', c.placeholder); r.append(c); c.addEventListener('keydown', e => { e.stopPropagation(); if (e.key === 'Enter' && c.value) this.joindre(n); if (e.key === 'Escape') this.garnirListe(); }); setTimeout(() => c.focus(), 0); }
      else if (!ici) r.append(bouton(tr('Rejoindre', 'Join'), 'petit', () => s === 'cle' ? this.garnirListe(n) : this.joindre(n)));
    }
  },
  joindre(n) { const v = this.liste.find(l => l[0] === n); Pastille.dire(tr(`Connexion à ${n}…`, `Joining ${n}…`)); setTimeout(() => { this.actuel = n; if (v[2] === 'cle') v[2] = 'su'; if (B.mode === 'reseaux') this.garnirListe(); Avis.envoyer({ app: 'reglage', titre: tr(`Connecté à ${n}`, `Connected to ${n}`), niveau: 'discret' }); Pastille.dire(tr(`Connecté à ${n}`, `Connected to ${n}`)); }, 900); },
};
ajouterVolet('sort', { dims: () => [Math.min(620, L - 24), 372], entrer: () => Reseau.garnirSort() });
ajouterVolet('reseaux', { dims: () => [Math.min(440, L - 24), 74 + 5 * 66], entrer: () => Reseau.garnirListe() });
$('#goutte').addEventListener('click', () => B.aller('sort'));

// --- Capture (AUD-007) : écran, fenêtre, zone ; image ou vidéo ----------------------------------------------------------------
const Capture = {
  type: 'image', quoi: 'ecran', zone: null, film: 0,
  garnir() { const v = VOLETS.capture.e, seg = (cle, l) => { const s = creer('div', 'segment'); for (const [k, n] of l) { const b = bouton(n, '', () => { this[cle] = k; this.garnir(); if (cle === 'quoi' && k === 'zone') this.choisir(); else this.lever(); }); b.setAttribute('aria-pressed', this[cle] === k); s.append(b); } return s; }; v.replaceChildren(seg('type', [['image', tr('Image', 'Picture')], ['video', tr('Vidéo', 'Video')]]), seg('quoi', [['ecran', tr('Écran', 'Screen')], ['fenetre', tr('Fenêtre', 'Window')], ['zone', tr('Zone', 'Area')]]), bouton(this.type === 'image' ? tr('Prendre', 'Take') : tr('Filmer', 'Record'), 'petit plein grand', () => this.prendre())); },
  choisir() { this.lever(); const e = $('#scene').appendChild(creer('div', 'cadrage', '<i></i>')); this.e = e; const z2 = this.zone = { x: L * 0.25, y: H * 0.2, l: L * 0.5, h: H * 0.42 }, peint = () => { e.firstChild.style.cssText = `left:${z2.x}px;top:${z2.y}px;width:${z2.l}px;height:${z2.h}px`; e.firstChild.dataset.t = `${Math.round(z2.l)} × ${Math.round(z2.h)}`; }; this.peint = peint; peint(); geste(e, q => ({ bouge: r => { z2.x = Math.min(q.x, r.x); z2.y = Math.min(q.y, r.y); z2.l = Math.max(8, Math.abs(r.x - q.x)); z2.h = Math.max(8, Math.abs(r.y - q.y)); peint(); }, fin: () => this.prendre() })); },
  lever() { this.e?.remove(); this.e = null; },
  clavier(k, maj) { if (!this.e || !k.startsWith('arrow')) return false; const p = 16, z2 = this.zone, d = { arrowleft: [-p, 0], arrowright: [p, 0], arrowup: [0, -p], arrowdown: [0, p] }[k]; if (maj) { z2.l = Math.max(16, z2.l + d[0]); z2.h = Math.max(16, z2.h + d[1]); } else { z2.x += d[0]; z2.y += d[1]; } this.peint(); return true; },
  image() { // copie de la scène sans la Barre ni les avis (AUD-008)
    const c = document.createElement('canvas'), k = 0.5, z2 = this.quoi === 'zone' && this.zone || (this.quoi === 'fenetre' && active ? { x: active.x.valeur, y: active.y.valeur, l: active.l.valeur, h: active.h.valeur } : { x: 0, y: 0, l: L, h: H }); c.width = z2.l * k; c.height = z2.h * k; const x = c.getContext('2d'); Fond.redessiner?.(); x.scale(k, k); x.translate(-z2.x, -z2.y); try { x.drawImage($('#fond'), 0, 0, L, H); } catch { /* toile indisponible */ }
    for (const f of visibles().sort((a, b) => a.e.style.zIndex - b.e.style.zIndex)) { x.save(); x.beginPath(); x.roundRect(f.x.valeur, f.y.valeur, f.l.valeur, f.h.valeur, 18); x.clip(); x.fillStyle = getComputedStyle(f.e).backgroundColor; x.fillRect(f.x.valeur, f.y.valeur, f.l.valeur, f.h.valeur); const s = scene.getBoundingClientRect(); for (const n of f.e.querySelectorAll('canvas')) { const r = n.getBoundingClientRect(); x.drawImage(n, (r.left - s.left) / echelle, (r.top - s.top) / echelle, r.width / echelle, r.height / echelle); } x.fillStyle = getComputedStyle(f.e).color; x.font = '650 15px "Mona Sans"'; x.fillText(f.titre, f.x.valeur + 22, f.y.valeur + 32); for (const n of f.e.querySelectorAll('h1,h2,.bloc > div')) { const r = n.getBoundingClientRect(); x.font = n.matches('h1') ? '750 40px "Mona Sans"' : n.matches('h2') ? '700 22px "Mona Sans"' : '450 16px "Mona Sans"'; if (!n.querySelector('h1,h2')) { let ly = (r.top - s.top) / echelle + 18, li = ''; for (const m of n.textContent.split(' ')) { if (x.measureText(li + m).width > r.width / echelle) { x.fillText(li, (r.left - s.left) / echelle, ly); ly += 26; li = ''; } li += `${m} `; } x.fillText(li, (r.left - s.left) / echelle, ly); } } x.restore(); } return c;
  },
  prendre() {
    this.lever(); if (this.type === 'video' && !this.film) { B.aller('apps'); this.film = Date.now(); this.n = setInterval(etatsGarnir, 1000); etatsGarnir(); return Pastille.dire(tr('L\'écran est filmé', 'The screen is being recorded')); }
    const c = this.image(), nom = `${tr('Capture', 'Capture')} ${heureDe(new Date()).replace(':', ' h ')}`; B.aller('apps'); const e = $('#scene').appendChild(creer('div', 'eclair')); setTimeout(() => e.remove(), 500); FS.ajouter(FS.dossier('Images'), { nom, genre: 'image', toile: c }); Avis.envoyer({ app: 'photos', titre: nom, texte: tr('Rangée dans Images et copiée.', 'Saved to Pictures and copied.'), actions: [{ nom: tr('Voir', 'View'), fait: () => ouvrirImage({ nom, toile: c }) }] });
  },
  arreter() { clearInterval(this.n); const s = Math.round((Date.now() - this.film) / 1000); this.film = 0; etatsGarnir(); FS.ajouter(FS.dossier('Images'), { nom: tr(`Vidéo de l'écran, ${s} s`, `Screen video, ${s} s`), genre: 'image', toile: this.image() }); Avis.envoyer({ app: 'photos', titre: tr('Vidéo de l\'écran gardée', 'Screen video saved'), texte: `${s} s` }); },
};
ajouterVolet('capture', { dims: () => [Math.min(640, L - 24), portrait ? 132 : 76], entrer: () => Capture.garnir(), sortir: () => Capture.lever() });

// --- Éteindre ---------------------------------------------------------------------------------------------------------------------
const Arret = {
  garnir() { VOLETS.arret.e.replaceChildren(...[['verrouiller', tr('Verrouiller', 'Lock'), '<rect x="5" y="11" width="14" height="10" rx="3"/><path d="M8 11V8a4 4 0 0 1 8 0v3" fill="none" stroke="currentColor" stroke-width="2.500"/>', verrouiller], ['veille', tr('Veille', 'Sleep'), '<path d="M14 2a10.500 10.500 0 1 0 8 15A9.500 9.500 0 0 1 14 2z"/>', () => this.veille()], ['redemarrer', tr('Redémarrer', 'Restart'), '<path d="M12 4a8 8 0 1 1-7.500 5.200" fill="none" stroke="currentColor" stroke-width="2.600" stroke-linecap="round"/><path d="M4 2v8h8z"/>', () => this.sortir(true)], ['eteindre', tr('Éteindre', 'Shut down'), '<path d="M12 2v10M6.500 5.500a8.500 8.500 0 1 0 11 0" fill="none" stroke="currentColor" stroke-width="2.600" stroke-linecap="round"/>', () => this.sortir(false)]].map(([id, n, d, f]) => bouton(`<svg viewBox="0 0 24 24">${d}</svg><span>${n}</span>`, `carre ${id}`, f))); },
  veille() { verrouiller(); D.expo.viser(0); setTimeout(() => { const r = () => { D.expo.viser(1); removeEventListener('pointerdown', r); removeEventListener('keydown', r); }; addEventListener('pointerdown', r); addEventListener('keydown', r); }, 500); },
  async sortir(encore) { // dit ce qui bloque, attend, puis éteint
    const sale = fenetres.find(f => f.outil?.nonEnregistre && f.ouverte); if (sale && !this.force) { this.force = true; activer(sale); B.aller('apps'); return Avis.envoyer({ app: sale.app, titre: tr(`« ${sale.titre} » n'est pas enregistré`, `“${sale.titre}” is not saved`), niveau: 'important', actions: [{ nom: tr('Éteindre quand même', 'Shut down anyway'), fait: () => this.sortir(encore) }, { nom: tr('Rester', 'Stay'), fait: () => { this.force = false; } }] }); }
    this.force = false; for (const id of [...Echeances.l.keys()]) Echeances.rendre(id); for (const f of [...fenetres]) if (f.ouverte || f.reduite) f.fermer(); B.aller('verrou'); V.ouvert = false; V.garde = null; B.y.viser(140); cadrer('eteint'); D.g[0].viser(-3); D.d[0].viser(3); D.b[1].viser(3); D.expo.viser(0); await attendre(1500); if (encore) return demarrer(); const r = () => { removeEventListener('pointerdown', r); removeEventListener('keydown', r); demarrer(); }; addEventListener('pointerdown', r); addEventListener('keydown', r);
  },
};
ajouterVolet('arret', { dims: () => [Math.min(520, L - 24), 136], entrer() { Arret.garnir(); VOLETS.arret.e.querySelector('button').focus({ preventScroll: true }); } });

// --- Réglages rapides ----------------------------------------------------------------------------------------------------------------
const GLYPHES = { wifi: '<path d="M12 4a16 16 0 0 1 11 4.500l-2.600 2.600a12.500 12.500 0 0 0-16.800 0L1 8.500A16 16 0 0 1 12 4z"/><path d="M12 11a9 9 0 0 1 6.300 2.500l-2.600 2.700a5.300 5.300 0 0 0-7.400 0l-2.600-2.700A9 9 0 0 1 12 11z"/><circle cx="12" cy="19.500" r="2.300"/>', bluetooth: '<path d="M6 7l12 10-6 5V2l6 5L6 17" fill="none" stroke="currentColor" stroke-width="2.400" stroke-linejoin="round" stroke-linecap="round"/>', silence: '<path d="M14 2a10.500 10.500 0 1 0 8 15A9.500 9.500 0 0 1 14 2z"/>', presentation: '<path d="M2 3h20v13H2z"/><path d="M12 16v5M7 22h10" stroke="currentColor" stroke-width="2.400" stroke-linecap="round"/>', profil: '<path d="M14 1L4 14h7l-1 9 10-13h-7z"/>', mouvement: '<path d="M3 3h5v18H3z"/><path d="M11 5a7 7 0 0 1 0 14z"/>' };

function reglagesGarnir() {
  const v = $('#v-reglages'); v.style.height = '562px'; v.innerHTML = `<div class="reglage" id="soleil" style="top:16px"><canvas></canvas><span>${t('soleil')}</span><div class="astre"></div></div>${[['lumiere', 146], ['son', 220]].map(([n, y]) => `<div class="reglage" data-r="${n}" role="slider" tabindex="0" aria-label="${nomR(Reglage[n])}" style="top:${y}px"><div class="plein"></div><span>${t(n)}</span><span class="val mesure"></span></div>`).join('')}<div class="bascules"></div><div class="pied-r"></div>`;
  const c = v.querySelector('canvas'), x = c.getContext('2d'); c.width = 736; c.height = 236; const g = x.createLinearGradient(0, 0, 736, 0); for (const [p, k] of [[0, '#F0A78F'], [0.33, '#5CC2C8'], [0.66, '#E2522A'], [1, '#0B1A2C']]) g.addColorStop(p, k); x.fillStyle = g; x.fillRect(0, 0, 736, 236); x.strokeStyle = '#ffffff66'; x.lineWidth = 3; x.setLineDash([2, 9]); x.lineCap = 'round'; x.beginPath(); for (let i = 0; i <= 60; i++) x.lineTo(60 + i / 60 * 616, 190 - Math.sin(i / 60 * Math.PI) * 74); x.stroke();
  const prop = (e, r) => { const b = e.getBoundingClientRect(), s = scene.getBoundingClientRect(); return (r.x - (b.left - s.left) / echelle) / (b.width / echelle); };
  geste($('#soleil'), q => { const va = r => regler('soleil', borner((prop($('#soleil'), r) * 368 - 30) / 308) * 100); va(q); return { bouge: va }; });
  for (const n of ['lumiere', 'son']) { const e = v.querySelector(`[data-r=${n}]`); geste(e, (q, ev) => { if (ev.button) return null; const va = r => regler(n, borner(prop(e, r), n === 'lumiere' ? 0.1 : 0, 1) * 100); va(q); return { bouge: va }; }); surMenu(e, q => (Echeances.demander(n, null, q.x, q.y), null)); e.addEventListener('keydown', k => { const d = { ArrowLeft: -5, ArrowDown: -5, ArrowRight: 5, ArrowUp: 5 }[k.key]; if (d) { k.preventDefault(); k.stopPropagation(); regler(n, borner(Reglage[n].v + d, Reglage[n].min, 100)); } }); }
  v.querySelector('.bascules').append(...['wifi', 'bluetooth', 'silence', 'presentation', 'profil', 'mouvement'].map(n => {
    const r = Reglage[n], b = bouton(`<svg viewBox="0 0 24 24">${GLYPHES[n]}</svg><span>${n === 'wifi' && r.v ? Reseau.actuel : nomR(r)}<small></small></span>`, 'bascule', () => { if (n === 'profil') { const o = r.options.map(q => q[0]); regler(n, o[(o.indexOf(r.v) + 1) % 3]); } else regler(n, !r.v); }); b.dataset.b = n; b.setAttribute('aria-pressed', n === 'profil' ? r.v !== 'equilibre' : !!r.v); b.querySelector('small').textContent = Echeances.fin(n) || (n === 'profil' ? valR(r) : ''); b.classList.toggle('hachure', Echeances.l.has(n)); surMenu(b, q => n === 'wifi' ? [{ nom: tr('Choisir un réseau', 'Choose a network'), fait: () => B.aller('reseaux') }, { nom: tr('Couper pour un temps', 'Off for a while'), fait: () => Echeances.demander(n, false, q.x, q.y) }] : (Echeances.demander(n, null, q.x, q.y), null)); return b;
  }));
  v.querySelector('.pied-r').append(creer('span', '', `${TRAITS.batterie} 62 %, ${tr('environ 4 h', 'about 4 h')}`), ...[[tr('Réseaux', 'Networks'), GLYPHES.wifi, () => B.aller('reseaux')], [tr('Capture', 'Capture'), '<path d="M4 8V4h4M16 4h4v4M20 16v4h-4M8 20H4v-4" fill="none" stroke="currentColor" stroke-width="2.600" stroke-linecap="round" stroke-linejoin="round"/>', () => B.aller('capture')], [tr('Tous les réglages', 'All settings'), '<path d="M3 7h18M3 17h18" stroke="currentColor" stroke-width="2.600" stroke-linecap="round"/><circle cx="15" cy="7" r="3.400"/><circle cx="8" cy="17" r="3.400"/>', () => ouvrirReglages()], [tr('Éteindre', 'Shut down'), '<path d="M12 2v10M6.500 5.500a8.500 8.500 0 1 0 11 0" fill="none" stroke="currentColor" stroke-width="2.600" stroke-linecap="round"/>', () => B.aller('arret')]].map(([n, d, f]) => { const b = bouton(`<svg viewBox="0 0 24 24">${d}</svg>`, 'rondr', f); b.setAttribute('aria-label', n); b.title = n; return b; }));
}
observateurs.add(id => { if (!id || !['lumiere', 'son', 'soleil', 'langue'].includes(id)) reglagesGarnir(); });
function dessinerReglages() {
  ecrire($('#ombre'), { opacity: ((1 - borner(lumiere.valeur / 100)) * 0.75).toFixed(3) }); if (B.volets.reglages.valeur < 0.01) return;
  const h = G.astre.valeur; $('#soleil .astre').style.transform = `translate(${30 + h * 308 - 22}px,${95 - Math.sin(borner(h) * Math.PI) * 37 - 22}px)`;
  for (const [n, m] of [['lumiere', lumiere], ['son', son]]) { const e = $(`[data-r=${n}]`); e.querySelector('.plein').style.transform = `scaleX(${borner(m.valeur / 100)})`; ecrire(e.querySelector('.val'), { texte: `${Math.round(m.valeur)}` }); }
}

// --- États de la Barre : seulement ce qui n'est pas normal --------------------------------------------------------------------------
etats = () => [
  Capture.film && { id: 'film', html: `<i class="point"></i>${tr('Écran', 'Screen')} ${Math.floor((Date.now() - Capture.film) / 1000)} s` },
  Reseau.tout && { id: 'tout', html: tr('tout coupé', 'all cut') },
  Echeances.l.size && { id: 'ech', html: `<i class="hach"></i>${Echeances.l.size}` },
  Reglage.silence.v && { id: 'lune', html: TRAITS.lune },
  Avis.liste.length && !Reglage.silence.v && { id: 'avis', html: `<i class="nb-a">${Avis.liste.length}</i>` },
].filter(Boolean);
$('#etats').addEventListener('click', e => { e.stopImmediatePropagation(); const s = e.target.closest('.etat')?.dataset.e; if (s === 'film') return Capture.arreter(); if (s === 'tout') return Reseau.toutCouper(); B.aller(s === 'ech' ? 'echeances' : s === 'avis' || s === 'lune' || e.target.closest('.heure') ? 'avis' : 'reglages'); }, true);

// --- Clavier à l'écran et carte des touches ---------------------------------------------------------------------------------------------
const RANGS = { azerty: ['&é"\'(-è_çà)=', 'azertyuiop^$', 'qsdfghjklmù*', '<wxcvbn,;:!'], qwerty: ['1234567890-=', 'qwertyuiop[]', "asdfghjkl;'\\", 'zxcvbnm,./'], intl: ['1234567890-=', 'qwertyuiop[]', "asdfghjkl;'\\", 'zxcvbnm,./'] };
const Touches = {
  p: M(0, 'vif', 0.002),
  montrer(oui) { this.e ??= $('#scene').appendChild(creer('div', 'touches')); if (oui) this.garnir(); this.p.viser(oui ? 1 : 0); this.haut = oui ? this.e.offsetHeight + 8 : 0; B.visees(); },
  garnir() { this.e.replaceChildren(...RANGS[Reglage.agencement.v].map(r => { const d = creer('div'); d.append(...[...r].map(c => { const b = bouton(echapper(c), '', () => this.taper(c)); b.addEventListener('pointerdown', e => e.preventDefault()); return b; })); return d; }), (() => { const d = creer('div'); for (const [n, c, k] of [[tr('fermer', 'close'), '', 'f'], [tr('espace', 'space'), ' ', 'esp'], ['⌫', '\b', ''], ['↵', '\n', '']]) { const b = bouton(n, k, () => k === 'f' ? regler('ecranclavier', false) : this.taper(c)); b.addEventListener('pointerdown', e => e.preventDefault()); d.append(b); } return d; })()); },
  taper(c) { const e = document.activeElement; if (c === '\n') return e.dispatchEvent(new KeyboardEvent('keydown', { key: 'Enter', bubbles: true })); if (c === '\b') document.execCommand('delete'); else document.execCommand('insertText', false, c); },
  dessiner() { if (!this.e) return; const p = this.p.valeur; ecrire(this.e, { visibility: p < 0.01 ? 'hidden' : 'visible', transform: `translate(-50%,${((1 - p) * 340).toFixed(1)}px)` }); },
};
const RACCOURCIS = () => [['Super', tr('Recherche', 'Search')], ['Super Tab, Alt Tab', tr('Fenêtres', 'Windows')], ['Super ← → ↑ ↓', tr('Placer, agrandir, réduire', 'Place, maximise, minimise')], ['Super D', tr('Tout réduire', 'Minimise all')], ['F11', tr('Plein écran', 'Full screen')], ['Alt F4', tr('Fermer', 'Close')], ['Super 1…9', tr('Application de ce rang', 'App of this rank')], ['Super Page ↑ ↓', tr('Espace précédent, suivant', 'Previous, next Space')], ['Super Z', tr('Fil de ce document', 'Thread of this document')], ['Super T', tr('Échéances', 'Timers')], ['Super N', tr('Avis et agenda', 'Notices and calendar')], ['Super L', tr('Verrouiller', 'Lock')], [tr('Super Espace', 'Super Space'), tr('Clavier suivant', 'Next keyboard')], [tr('Impr', 'Print'), tr('Capture', 'Capture')], [tr('Ctrl Maj Échap', 'Ctrl Shift Esc'), tr('Santé de l\'ordinateur', 'Computer health')], [tr('Super Échap', 'Super Esc'), tr('Couper réseau, micro, caméra', 'Cut network, mic, camera')], ['Super ?', tr('Cette carte', 'This map')]];
ajouterVolet('carte', { dims: () => portrait ? [L - 24, 620] : [820, 420], entrer() { VOLETS.carte.e.replaceChildren(creer('h2', '', tr('Raccourcis', 'Shortcuts')), creer('div', 'carte', RACCOURCIS().map(([k, n]) => `<div><kbd>${k}</kbd><span>${n}</span></div>`).join('')), creer('p', 'vide', tr('Dans un navigateur, Ctrl remplace Super.', 'In a browser, Ctrl stands for Super.'))); } });

// --- Diagnostic sans modèle, calcul, sources de la Recherche -------------------------------------------------------------------------------
const calcul = q => { const s = q.replace(/,/g, '.').replace(/×/g, '*').replace(/÷/g, '/').replace(/\s/g, ''); if (!/^[\d.()+\-*/%]+$/.test(s) || !/\d[+\-*/%]\(?-?\d/.test(s)) return null; let i = 0; const c = () => s[i], fact = () => { if (c() === '-') { i++; return -fact(); } if (c() === '(') { i++; const v = som(); i++; return v; } const d = i; while (/[\d.]/.test(c() ?? '')) i++; return parseFloat(s.slice(d, i)); }, prod = () => { let v = fact(); while ('*/%'.includes(c() ?? '?')) { const o = s[i++], w = fact(); v = o === '*' ? v * w : o === '/' ? v / w : v % w; } return v; }, som = () => { let v = prod(); while ('+-'.includes(c() ?? '?')) { const o = s[i++], w = prod(); v = o === '+' ? v + w : v - w; } return v; }; const v = som(); return Number.isFinite(v) && i >= s.length ? +v.toFixed(8) : null; };
sources = ({ q, n, nb, mot, nuit }) => {
  const apps = [...new Set([...EPINGLES, 'reglage', 'boutique', 'calcul', 'terminal', 'sante', ...Object.keys(APPLIS)])].map(a => ({ id: a, ic: a, nom: nomApp(a), quoi: t('app'), mots: APPLIS[a]?.mots ?? a, fait: () => activerApp(a) }));
  if (!n) return apps.slice(0, 5); const res = [], c = calcul(q); if (c != null) res.push({ id: 'calc', ic: 'calcul', nom: String(c).replace('.', langue === 'fr' ? ',' : '.'), quoi: q.trim(), fait: () => navigator.clipboard?.writeText(String(c)).catch(() => {}) });
  const reg = Object.values(Reglage).map(r => ({ id: `r-${r.id}`, regl: r.id, ic: 'reglage', nom: nomR(r), quoi: valR(r), mots: `${r.mots} ${r.fr} ${r.en}`, valeur: r.type === 'jauge' && nb != null ? borner(nb, r.min, r.max) : null, de: r.type === 'jauge' ? r.v : null, fait() { if (this.valeur != null) regler(r.id, this.valeur); else if (r.type === 'bascule') { regler(r.id, !r.v); Pastille.dire(`${nomR(r)} : ${valR(r)}`); } else ouvrirReglages(r.rub); } }));
  const act = [['nuit', t(nuit ? 'jour' : 'nuit'), 'nuit jour night day theme sombre clair', () => regler('soleil', nuit ? 33 : 100)], ['verrou', tr('Verrouiller', 'Lock'), 'verrouiller lock', verrouiller], ['arret', tr('Éteindre ou redémarrer', 'Shut down or restart'), 'eteindre arreter redemarrer shutdown restart quitter', () => B.aller('arret')], ['capture', tr('Capture d\'écran', 'Screenshot'), 'capture ecran impr screenshot photo', () => B.aller('capture')], ['corbeille', tr('Corbeille', 'Bin'), 'corbeille poubelle trash bin supprime', () => ouvrirDossier(FS.corbeille)], ['raccourcis', tr('Raccourcis', 'Shortcuts'), 'raccourcis touches clavier shortcuts aide help', () => B.aller('carte')], ['sante', tr('Pourquoi mon ordinateur est lent ?', 'Why is my computer slow?'), 'lent lenteur slow chaud bloque rame diagnostic gestionnaire taches task manager', () => activerApp('sante')], ['panneau', tr('Tous les réglages', 'All settings'), 'panneau configuration control panel preferences reglages settings', () => ouvrirReglages()], ['maj', tr('Versions d\'ABIB', 'ABIB versions'), 'mise jour version update retour', () => ouvrirReglages('maj')]].map(([id, nom, mots, fait]) => ({ id, ic: 'reglage', nom, quoi: tr('Action', 'Action'), mots, fait }));
  const fen = fenetres.filter(f => f.ouverte || f.reduite).map(f => ({ id: `f-${f.id}`, ic: f.app, nom: f.titre, quoi: tr('Fenêtre ouverte', 'Open window'), mots: '', fait: () => activer(f) })), fic = FS.tous().map((o, i) => ({ id: `d-${i}`, ic: o.genre === 'image' ? 'photos' : o.enfants ? 'fichiers' : 'ecrire', nom: o.nom, quoi: o.parent?.nom ?? '', mots: '', fait: () => ouvrirObjet(o) }));
  const m = norme(mot || q).trim().split(/\s+/).filter((x, i, l) => l.length === 1 || !/^(de|du|des|le|la|les|l|mon|ma|mes|the|my|of|a|to)$/.test(x)), note = r => { const noms = norme(r.nom), tous = `${noms} ${norme(r.mots)}`.split(/[^a-z0-9é]+/); if (noms === m.join(' ')) return 4; if (!m.every(x => tous.some(y => y.startsWith(x)))) return 0; return noms.startsWith(m[0]) ? 3 : noms.split(/\s+/).some(y => y.startsWith(m[0])) ? 2 : 1; }; const vus = new Set();
  return [...res, ...[...(nb != null ? reg.filter(r => r.valeur != null) : []), ...apps, ...reg, ...act, ...fen, ...fic].map((r, i) => ({ r, k: note(r) + (nb != null && r.valeur != null ? 1.5 : 0), i })).filter(x => x.k >= 1 && note(x.r)).sort((a, b) => b.k - a.k || a.i - b.i).map(x => x.r).filter(r => !vus.has(r.nom) && vus.add(r.nom))];
};

// --- Application figée (BUR-005) -------------------------------------------------------------------------------------------------------------
function figer(f = active) { if (!f || f.figee) return; f.figee = true; f.e.classList.add('figee'); setTimeout(() => { if (!f.figee) return; const d = f.e.appendChild(creer('div', 'secousse', `<b>${tr(`${f.titre} ne répond plus`, `${f.titre} is not responding`)}</b><span>${tr('Le reste du bureau fonctionne.', 'The rest of the desktop works.')}</span>`)); const g = d.appendChild(creer('div', 'gestes')), fin = () => { f.figee = false; f.e.classList.remove('figee'); d.remove(); }; g.append(bouton(tr('Attendre', 'Wait'), 'petit plein', fin), bouton(tr('Fermer sans enregistrer', 'Close without saving'), 'petit', () => { fin(); f.fermer(); })); }, visite.active ? 400 : 5000); }

// --- Raccourcis --------------------------------------------------------------------------------------------------------------------------------
let superSeul = false;
const ecrit = e => e.target.isContentEditable || e.target.matches?.('input, textarea');
addEventListener('keydown', e => {
  if (visite.active) { if (e.key === 'Escape') visite.arreter(); return; }
  superSeul = e.key === 'Meta'; const k = e.key.toLowerCase(), mod = e.metaKey || e.ctrlKey, fait = f => { e.preventDefault(); f(); };
  if (!V.ouvert) { if (B.mode !== 'verrou') return; if (k === 'enter') { if (!e.target.closest('#reglette')) ouvrirSession(); } else if (k === 'escape') { $('#phrase').value = ''; perler(); } else if (e.key.length === 1 && !mod && document.activeElement !== $('#phrase') && !(k === ' ' && e.target.closest('button'))) { e.preventDefault(); $('#phrase').focus({ preventScroll: true }); taper(e.key); } return; }
  if (Menu.ouvert) { if (Menu.clavier(k)) e.preventDefault(); return; }
  if (!Voisin.e.hidden && k.startsWith('arrow')) { const l = [...Voisin.e.querySelectorAll('button')], i = l.indexOf(document.activeElement); return fait(() => l.at((i + (k === 'arrowdown' || k === 'arrowright' ? 1 : -1)) % l.length).focus()); }
  if ((k === 'escape' && e.ctrlKey && e.shiftKey) || (k === 'delete' && e.ctrlKey && e.altKey)) return fait(() => k === 'delete' ? B.basculer('arret') : activerApp('sante'));
  if (k === 'escape' && mod) return fait(() => Reseau.toutCouper());
  if (k === 'escape') { if (!Voisin.e.hidden) return Voisin.fermer(); if (B.mode !== 'apps') return B.aller(B.mode === 'reseaux' ? 'reglages' : 'apps'); if (ensemble) return vue(false); if (active?.rangee === 'ecran') active.ranger(''); return; }
  if ((k === 'tab' && (e.altKey || mod)) || (mod && k === '²')) return fait(() => { if (!ensemble) { vue(true); Ensemble.choix = 0; } Ensemble.clavier('tab'); });
  if (ensemble && !mod) { if (Ensemble.clavier(k)) e.preventDefault(); return; }
  if (Capture.clavier(k, e.shiftKey)) return e.preventDefault();
  if (k === 'printscreen') return fait(() => B.basculer('capture')); if (k === 'f11') return fait(() => active?.ranger(active.rangee === 'ecran' ? '' : 'ecran')); if (k === 'f4' && e.altKey) return fait(() => active?.fermer());
  if (mod) {
    const s = { k: () => B.basculer('recherche'), z: () => ecrit(e) && !e.shiftKey && !e.metaKey ? null : B.basculer('fil'), l: verrouiller, ',': () => B.basculer('carte'), '?': () => B.basculer('carte'), t: () => B.basculer('echeances'), n: () => B.basculer('avis'), d: toutReduire, w: () => active?.fermer(), ' ': () => { const o = Reglage.agencement.options.map(q => q[0]); regler('agencement', o[(o.indexOf(Reglage.agencement.v) + 1) % o.length]); }, pageup: () => allerEspace(Espaces.i - 1), pagedown: () => { if (Espaces.i === Espaces.noms.length - 1 && visibles().length) Espaces.noms.push(''); allerEspace(Espaces.i + 1); } }[k];
    if (s) { if (k === 'z' && ecrit(e) && !e.metaKey) return; return fait(s); } if (/^[1-9]$/.test(k)) return fait(() => APPS[k - 1] && lancer(APPS[k - 1])); if (e.altKey && k === 's') return fait(() => regler('lecteur', !Reglage.lecteur.v));
    if (k.startsWith('arrow') && active && B.mode === 'apps' && !(ecrit(e) && !e.metaKey)) return fait(() => { const r = active.rangee, h = r[0] === 'h' && r.length === 2, b = r[0] === 'b'; const cible = { arrowleft: 'gauche', arrowright: 'droite', arrowup: r === 'gauche' ? 'hg' : r === 'droite' ? 'hd' : r === 'bg' ? 'gauche' : r === 'bd' ? 'droite' : 'plein', arrowdown: r === 'gauche' ? 'bg' : r === 'droite' ? 'bd' : r === 'hg' ? 'gauche' : r === 'hd' ? 'droite' : r === 'plein' || r === 'ecran' ? '' : null }[k]; cible === null ? active.reduire() : active.ranger(cible, true); });
  }
  if (B.mode === 'recherche') { if (k === 'arrowup' || k === 'arrowdown') fait(() => R.viser(R.choix + (k === 'arrowup' ? 1 : -1))); else if (k === 'enter') fait(() => R.agir(e.shiftKey)); }
  else if (B.mode === 'fil') { if (k === 'arrowleft' || k === 'arrowright') fait(() => F.viser(borner(F.i + (k === 'arrowright' ? 1 : -1), 0, F.temps.length - 1))); else if (k === 'enter' && e.target.tagName !== 'BUTTON') e.shiftKey ? F.restaurer() : F.acote(); }
  else if (B.mode === 'capture' && k === 'enter' && e.target.tagName !== 'BUTTON') Capture.prendre();
  else if (['arret', 'avis', 'sort', 'reseaux', 'echeances'].includes(B.mode) && k.startsWith('arrow') && !ecrit(e)) { const l = [...VOLETS[B.mode].e.querySelectorAll('button')], i = l.indexOf(document.activeElement); fait(() => l.at((i + (k === 'arrowright' || k === 'arrowdown' ? 1 : -1)) % l.length)?.focus()); }
  else active?.outil?.touche?.(e, k);
});
addEventListener('keyup', e => { if (e.key === 'Meta' && superSeul && V.ouvert) B.basculer('recherche'); if (e.key === 'Alt' && ensemble) Ensemble.clavier('enter'); });
scene.addEventListener('pointermove', e => { if (active?.rangee === 'ecran' && B.mode === 'apps') { const y = point(e).y, r = y > H - 5 || (B.rappel && y > H - 96); if (r !== !!B.rappel) { B.rappel = r; B.visees(); } } });
Boucle.mesure = adapter;

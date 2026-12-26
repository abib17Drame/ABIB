// SPDX-License-Identifier: MPL-2.0
// Même solution exacte que bibliotheques/abib-mouvement. Une seule boucle, éteinte au repos (MOU-004).
'use strict';
const RESSORTS = {
  net: { reponse: 0.200, amortissement: 1.00 },
  souple: { reponse: 0.340, amortissement: 0.86 },
  vif: { reponse: 0.440, amortissement: 0.68 },
  ample: { reponse: 1.300, amortissement: 0.92 }, // lumière et décor
};

const Boucle = {
  mobiles: new Set(), rendus: new Set(), image: 0, avant: 0, reduits: false, ralenti: 1,
  reveiller(m) {
    this.mobiles.add(m);
    if (!this.image) { this.avant = performance.now(); this.image = requestAnimationFrame(t => this.tour(t)); }
  },
  tour(t) {
    const dt = Math.max(0, t - this.avant) / 1000 / this.ralenti;
    this.mesure?.(t - this.avant); this.avant = t; this.image = 0;
    for (const m of this.mobiles) { m.avancer(dt); if (m.auRepos()) this.mobiles.delete(m); }
    for (const r of this.rendus) r();
    if (this.mobiles.size && !this.image) this.image = requestAnimationFrame(u => this.tour(u));
  },
};

class Mobile {
  constructor(valeur, ressort = 'souple', seuil = 0.1) {
    Object.assign(this, { valeur, cible: valeur, vitesse: 0, ressort, seuil, retard: 0 });
  }
  auRepos() { return this.valeur === this.cible && this.vitesse === 0; }
  viser(cible, { ressort, retard = 0 } = {}) {
    if (ressort) this.ressort = ressort;
    this.cible = cible; this.retard = retard;
    if (Boucle.reduits) { this.valeur = cible; this.vitesse = 0; }
    Boucle.reveiller(this);
    return this;
  }
  poser(valeur) { this.valeur = this.cible = valeur; this.vitesse = 0; Boucle.reveiller(this); return this; }
  suivre(valeur, vitesse) { this.valeur = this.cible = valeur; this.vitesse = vitesse; Boucle.reveiller(this); }
  avancer(t) {
    if (this.retard > 0) { this.retard -= t; if (this.retard > 0) return; t = -this.retard; this.retard = 0; }
    if (this.auRepos()) return;
    const { reponse, amortissement: z } = RESSORTS[this.ressort], w = 2 * Math.PI / reponse;
    const y0 = this.valeur - this.cible, v0 = this.vitesse;
    let y, v;
    if (z < 1) {
      const wd = w * Math.sqrt(1 - z * z), e = Math.exp(-z * w * t), s = Math.sin(wd * t), c = Math.cos(wd * t), b = (v0 + z * w * y0) / wd;
      y = e * (y0 * c + b * s); v = e * wd * (b * c - y0 * s) - z * w * y;
    } else {
      const b = v0 + w * y0, e = Math.exp(-w * t);
      y = (y0 + b * t) * e; v = (v0 - w * b * t) * e;
    }
    if (Math.abs(y) < this.seuil && Math.abs(v) < this.seuil * 20) { this.valeur = this.cible; this.vitesse = 0; }
    else { this.valeur = this.cible + y; this.vitesse = v; }
  }
}

// Le soufre qui coule : le bord avant part vite, le bord arrière suit.
class Coulee {
  constructor(a = 0, b = 0) { this.a = new Mobile(a); this.b = new Mobile(b); }
  couler(a, b) {
    const avance = a + b > this.a.valeur + this.b.valeur;
    this.a.viser(a, { ressort: avance ? 'souple' : 'net' });
    this.b.viser(b, { ressort: avance ? 'net' : 'souple' });
  }
  poser(a, b) { this.a.poser(a); this.b.poser(b); }
  get debut() { return Math.min(this.a.valeur, this.b.valeur); }
  get fin() { return Math.max(this.a.valeur, this.b.valeur); }
}

const cascade = rang => 0.018 * Math.min(rang, 5);

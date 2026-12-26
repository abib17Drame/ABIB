// SPDX-License-Identifier: MPL-2.0
// Le Cran en relief. Trois volumes, un mur, un soleil. Dessiné seulement quand quelque chose bouge.
'use strict';
const Fond = (() => {
  const FRAGMENT = `precision highp float;
uniform vec2 taille, centre, tilt; uniform float zoom, heure, expo, accent; uniform vec3 g, b, d;
vec3 trois(vec3 a, vec3 j, vec3 s, vec3 n) { float h = heure * 3.; return h < 1. ? mix(a, j, h) : h < 2. ? mix(j, s, h - 1.) : mix(s, n, h - 2.); }
vec3 c(float r, float v, float bl) { return pow(vec3(r, v, bl) / 255., vec3(2.2)); }
float demi(vec2 p, float r) { return p.x > 0. ? max(length(p) - r, -p.x) : length(vec2(p.x, max(abs(p.y) - r, 0.))); }
float boite(vec2 p, vec2 h) { vec2 q = abs(p) - h; return length(max(q, 0.)) + min(max(q.x, q.y), 0.); }
float relief(float d2, float z, float h) { vec2 w = vec2(d2 + .035, abs(z) - h + .035); return min(max(w.x, w.y), 0.) + length(max(w, 0.)) - .035; }
vec3 pieces(vec3 p) {
  vec3 q = p - g; float x = relief(demi(vec2(-(q.x + .27), q.y - .27), .68), q.z - .42, .20);
  q = p - b; float y = relief(boite(q.xy, vec2(.135, .945)), q.z - .34, .24);
  q = p - d; float z = relief(demi(vec2(q.x - .27, q.y + .27), .68), q.z - .50, .22);
  return vec3(x, y, z);
}
float scene(vec3 p) { vec3 t = pieces(p); return min(min(t.x, t.y), min(t.z, p.z)); }
void main() {
  vec2 uv = (gl_FragCoord.xy * 2. - taille) / taille.y;
  vec3 ro = vec3(0., 0., 6.), rd = normalize(vec3(uv, -3.));
  float cx = cos(tilt.x), sx = sin(tilt.x), cy = cos(tilt.y), sy = sin(tilt.y);
  mat3 m = mat3(cx, 0., -sx, 0., 1., 0., sx, 0., cx) * mat3(1., 0., 0., 0., cy, sy, 0., -sy, cy);
  ro = m * ro; rd = m * rd; ro /= zoom; ro.xy -= centre; 
  float t = max(0., (ro.z - 1.15) / -rd.z); vec3 p;
  for (int i = 0; i < 54; i++) { p = ro + rd * t; float e = scene(p); if (e < .0012) break; t += e * .96; }
  p = ro + rd * t;
  vec2 e = vec2(.0016, 0.);
  vec3 n = normalize(vec3(scene(p + e.xyy) - scene(p - e.xyy), scene(p + e.yxy) - scene(p - e.yxy), scene(p + e.yyx) - scene(p - e.yyx)));
  vec3 q = pieces(p); float mur = p.z < .004 ? 1. : 0.;
  float az = mix(-1.05, 1.05, heure), el = mix(.62, 1., sin(heure * 3.1416));
  vec3 l = normalize(vec3(az, .62 * el + .18, .78));
  float o = 1., s = .02;
  for (int i = 0; i < 26; i++) { float h = scene(p + n * .006 + l * s); o = min(o, 9. * h / s); s += clamp(h, .012, .11); if (o < .01 || s > 2.) break; }
  o = clamp(o, 0., 1.); o = o * o * (3. - 2. * o);
  float ao = 0.; for (int i = 1; i < 5; i++) { float h = .055 * float(i * i) * .55 + .02; ao += (h - scene(p + n * h)) / h * exp2(-float(i)); } ao = clamp(1. - ao * .95, 0., 1.);
  float haut = clamp(uv.y * .5 + .5, 0., 1.), biais = clamp(uv.x * .22 + .5, 0., 1.);
  // Une seule famille : l'ardoise d'ABIB. L'heure change la clarté et la température, jamais la teinte (ADR-044).
  vec3 m1 = trois(c(214., 220., 232.), c(176., 196., 208.), c(66., 86., 106.), c(27., 44., 58.));
  vec3 m2 = trois(c(186., 204., 220.), c(208., 220., 226.), c(36., 50., 66.), c(14., 24., 33.));
  vec3 murC = mix(m2, m1, clamp(haut * .75 + biais * .35, 0., 1.));
  vec3 pA = trois(c(242., 243., 246.), c(246., 249., 250.), c(112., 134., 154.), c(48., 70., 88.));
  vec3 pB = trois(c(92., 108., 132.), c(48., 72., 88.), c(26., 40., 54.), c(30., 47., 61.));
  // Dans une fenêtre, le soufre dit « tu es ici » : l'objet y reste en ardoise.
  vec3 soufre = accent > .5 ? c(255., 200., 0.) : trois(c(150., 166., 188.), c(134., 158., 174.), c(74., 96., 118.), c(58., 82., 102.));
  float jaune = (mur < .5 && q.z <= q.x && q.z <= q.y) ? 1. : 0.;
  vec3 alb = mur > .5 ? murC : jaune > .5 ? soufre : q.x < q.y ? pA : pB;
  vec3 sol = trois(c(255., 236., 222.), c(255., 252., 246.), c(255., 224., 206.), c(150., 180., 214.)) * trois(vec3(1.72), vec3(1.6), vec3(1.6), vec3(.78));
  vec3 ciel = trois(c(208., 214., 232.), c(212., 226., 236.), c(132., 156., 182.), c(76., 104., 136.)) * trois(vec3(.62), vec3(.66), vec3(.60), vec3(.55));
  float nl = max(dot(n, l), 0.);
  vec3 col = alb * (sol * nl * o + ciel * ao * (.65 + .35 * n.y));
  float nuit = smoothstep(.6, 1., heure), pres = max(q.z, 0.);
  // La lueur éclaircit sans verdir : du jaune sur du bleu donnerait de l'olive.
  vec3 lueur = mix(vec3(1.), soufre, .22);
  col += lueur * alb * (1. - jaune) * exp(-pres * 5.) * ao * nuit * 2.2 * accent;
  col += soufre * jaune * nuit * (.75 + .5 * n.z) * mix(.3, 1., accent);
  vec3 hv = normalize(l - rd); col += sol * pow(max(dot(n, hv), 0.), 42.) * .22 * o * (1. - mur);
  col += ciel * pow(1. - max(dot(n, -rd), 0.), 4.) * .5 * (1. - mur);
  col *= expo * (1. - .16 * dot(uv * vec2(.5, .8), uv * vec2(.5, .8)));
  col = col * (1. + col * .12) / (1. + col * .42);
  col = pow(col, vec3(1. / 2.2));
  col += (fract(sin(dot(gl_FragCoord.xy, vec2(12.9898, 78.233))) * 43758.5453) - .5) * .014;
  gl_FragColor = vec4(col, 1.);
}`;
  let gl, prog, toile, noms = {}, avant = '', echelle = 1;
  return {
    actif: false,
    ouvrir(canvas) {
      toile = canvas; gl = canvas.getContext('webgl', { alpha: false, antialias: false, preserveDrawingBuffer: true, powerPreference: 'low-power' });
      if (!gl) return false;
      const compiler = (type, source) => { const s = gl.createShader(type); gl.shaderSource(s, source); gl.compileShader(s); if (!gl.getShaderParameter(s, gl.COMPILE_STATUS)) console.warn(gl.getShaderInfoLog(s)); return s; };
      prog = gl.createProgram();
      gl.attachShader(prog, compiler(gl.VERTEX_SHADER, 'attribute vec2 p; void main() { gl_Position = vec4(p, 0., 1.); }')); gl.attachShader(prog, compiler(gl.FRAGMENT_SHADER, FRAGMENT)); gl.linkProgram(prog);
      if (!gl.getProgramParameter(prog, gl.LINK_STATUS)) return false;
      gl.useProgram(prog); gl.bindBuffer(gl.ARRAY_BUFFER, gl.createBuffer()); gl.bufferData(gl.ARRAY_BUFFER, new Float32Array([-1, -1, 3, -1, -1, 3]), gl.STATIC_DRAW); gl.enableVertexAttribArray(0); gl.bindAttribLocation(prog, 0, 'p'); gl.vertexAttribPointer(gl.getAttribLocation(prog, 'p'), 2, gl.FLOAT, false, 0, 0);
      for (const n of ['taille', 'centre', 'tilt', 'zoom', 'heure', 'expo', 'accent', 'g', 'b', 'd']) noms[n] = gl.getUniformLocation(prog, n);
      return this.actif = true;
    },
    taille(l, h, e) { echelle = e; toile.width = Math.max(2, Math.round(l * e)); toile.height = Math.max(2, Math.round(h * e)); avant = ''; },
    dessiner(v) {
      if (!this.actif) return;
      const cle = JSON.stringify(v, (_, x) => typeof x === 'number' ? Math.round(x * 2000) : x); if (cle === avant) return; avant = cle;
      gl.viewport(0, 0, toile.width, toile.height); gl.uniform2f(noms.taille, toile.width, toile.height);
      for (const [n, x] of Object.entries(v)) Array.isArray(x) ? gl[`uniform${x.length}f`](noms[n], ...x) : gl.uniform1f(noms[n], x);
      gl.drawArrays(gl.TRIANGLES, 0, 3);
    },
  };
})();

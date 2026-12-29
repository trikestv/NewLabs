// Le moteur des mascottes : il écoute la sortie, mime la voix et suit le tempo du logiciel, quel que soit l'animal (animaux.ts).
// Deux temps à chaque image : la mascotte est dessinée en deux calques (ce qui est plein, ce qui brille), puis la carte graphique ajoute fumée, halo, ondes de choc, échos, rayons et particules.
// Sans carte graphique, ou en affichage allégé, les deux calques suffisent.
import { leger } from '../allure.ts'; import type { Mascotte } from './animaux.ts'; import type { Geste } from './animal.ts';
import { son } from './pont.ts';
import { COMPOSE, ECHO, FLOU, LUMIERE, POINTS_F, POINTS_V, SOMMETS } from './moteur.glsl.ts';
import { abs, BOITE, borne, calme, cos, CX, CY, doux, etoile, exp, floor, humeur, hypot, max, mele, min, PI, pose, random, rvb, sin, TAU, vers, type C2, type H, type RVB } from './trait.ts'; import { SOURCES } from './vega.ts';

export type Compagnon = { /** Clic sur la mascotte. */ caresse: () => void; /** Quelque chose change dans la chaîne : une gerbe de cette couleur. */ coup: (couleur?: string, force?: number) => void; /** On règle un effet : elle se concentre. */ touche: () => void; /** Effets coupés : ses néons s'éteignent. */ coupe: (oui: boolean) => void; fin: () => void };
const NB = 700, PAS = 8;

/** `simple` : sans carte graphique, pour une vignette. */
export function anime(hote: HTMLElement, scene: boolean, M: Mascotte, simple = false): Compagnon {
  const h = humeur(), atl = document.createElement('canvas'), ax = atl.getContext('2d')!, sobre = calme(); let ecran!: HTMLCanvasElement, gl: Moteur | null = null, sx: C2 | null = null, fini = false, minut: any = 0, anim = 0, der = 0, W = 0, H = 0, ech = 1, cx = 0, cy = 0, dpr = 1, lentes = 0, vues = 0, somme = 0, dernSon = performance.now(), dernGeste = performance.now(), dernCoup = 0, dernEcl = 0, dernGl = 0, regX = 0, regY = 0;
  const ondes: { t: number; f: number }[] = [], P: { x: number; y: number; vx: number; vy: number; v: number; d: number; s: number; r: number; w: number; c: RVB }[] = []; const buf = new Float32Array(NB * PAS), couleurs = [M.neon[2], M.neon[1], M.neon[0], '#FFFFFF'].map(rvb), lumieres = M.scene ?? [M.neon[2], M.neon[1], M.neon[0]].flatMap(rvb), { hoche: aH = 1, danse: aD = 1, penche: aP = 1, saut: aS = 1, vif: allant = 1 } = M.corps ?? {};
  /** Le geste en cours, et quand vient le prochain petit geste. */ let geste: { G: Geste; t: number; tour: boolean } | null = null, tic = 5 + random() * 5, dernTouche = -1e4;
  /** 2 : tout. 1 : sans fumée, échos ni rayons. 0 : sans carte graphique. */ let niveau = -1; const force = () => { try { const v = localStorage.getItem('nl-vega-niveau'); return v === null ? null : +v; } catch { return null; } };
  const monte = (n: number) => { if (simple) n = 0; gl?.fin(); gl = null; sx = null; ecran?.remove(); ecran = document.createElement('canvas'); ecran.setAttribute('aria-hidden', 'true'); if (n > 0) { gl = moteur(ecran, n, scene, lumieres, force() !== null, () => { if (!fini) monte(0); }); if (!gl) { ecran = document.createElement('canvas'); ecran.setAttribute('aria-hidden', 'true'); n = 0; } } if (!gl) sx = ecran.getContext('2d'); niveau = n; hote.append(ecran); hote.dataset.niveau = String(n); vues = somme = 0; W = 0; };
  monte(force() ?? (leger() ? 1 : 2));

  const etincelle = (x: number, y: number, vx: number, vy: number, s: number, d: number, c?: RVB) => { if (P.length >= NB - 1) P.shift(); P.push({ x, y, vx, vy, v: 0, d, s, r: random() * PI, w: (random() - .5) * 5, c: c ?? couleurs[floor(random() * 4)] }); };
  const gerbe = (n: number, f: number, c?: RVB) => { for (let i = 0; i < n; i++) { const a = random() * TAU, v = (60 + random() * 260) * f; etincelle(CX + cos(a) * 90, CY + sin(a) * 74, cos(a) * v, sin(a) * v - 30, 3 + random() * 9, .7 + random() * 1.1, random() < .7 ? c : undefined); } };
  const onde = (f: number) => { ondes.push({ t: h.t, f }); if (ondes.length > 4) ondes.shift(); };

  function ecoute(dt: number, n: number) {
    const viv = n - son.q < 300, db = viv && son.pk > 1e-4 ? 20 * Math.log10(son.pk) : -99, nv = borne((db + 44) / 42), ba = son.ba, moy = (a: number, b: number) => { let s = 0; for (let i = a; i < b; i++) s += h.ba[i]; return s / (b - a); };
    for (let i = 0; i < 24; i++) { const v = viv && db > -70 ? ba[i] : 0; h.ba[i] = vers(h.ba[i], v, v > h.ba[i] ? 38 : 9, dt); } h.niv = vers(h.niv, nv, nv > h.niv ? 24 : 5, dt); h.vite = vers(h.vite, nv, nv > h.vite ? 45 : 14, dt); if (nv > .3 && n - dernSon > 2500) h.surp = 1; if (nv > .05) dernSon = n;
    const g = moy(0, 5); h.grave = g; h.aigu = moy(19, 24); h.graveL = vers(h.graveL, g, 5, dt);
    // syllabes : la gueule suit la voix entre son creux et sa crête du moment, ce qui la referme entre deux mots même quand la musique continue ; les aigus seuls (s, ch) la serrent
    let m = 0, x = 0, a = 0; if (viv && db > -60) { for (let i = 6; i < 18; i++) { m += ba[i] / 12; x = max(x, ba[i]); } for (let i = 19; i < 24; i++) a += ba[i] / 5; } const u = .55 * m + .45 * x; h.voix = vers(h.voix, u, u > h.voix ? 50 : 30, dt); h.voixH = vers(h.voixH, h.voix, h.voix > h.voixH ? 40 : .9, dt); h.voixB = min(vers(h.voixB, h.voix, h.voix < h.voixB ? 25 : 4, dt), h.voixH * .85);
    const cible = borne((h.voix - h.voixB) / max(h.voixH - h.voixB, .12)) ** 1.3 * doux(.08, .3, h.voixH) * (1 - doux(.05, .3, a - m) * .7); h.k = vers(h.k, cible, cible > h.k ? 38 : 24, dt); h.f = vers(h.f, borne((moy(14, 18) - moy(8, 12)) * 3.2 + .35, -1, 1), 12, dt);
    const tp = son.joue ? son.beat + (viv ? (n - son.q) / 1000 * son.bpm / 60 : 0) : h.temps + dt * .5; h.temps = tp; const fr = tp - floor(tp); h.bat = son.joue ? exp(-fr * 4.5) * doux(.03, .4, h.niv) : 0;
    if (!sobre && g - h.graveL > .1 && g > .34 && n - dernCoup > 340 /* jamais plus de trois éclats par seconde */) { dernCoup = n; const f = borne((g - h.graveL) * 3 + .2); h.coup = max(h.coup, f * .8); onde(f); for (const p of P) { const dx = p.x - CX, dy = p.y - CY, l = hypot(dx, dy) || 1; p.vx += dx / l * f * 150; p.vy += dy / l * f * 150; } if (h.niv > .6) gerbe(floor(4 + f * 12), .55); }
    if (!sobre && nv - h.niv > .16 && nv > .72 && n - dernEcl > 420) { dernEcl = n; h.ecl = 1; }
    if (db > -.05) { h.alarme = 1; if (!sobre && n - dernGl > 1400) { dernGl = n; h.gl = .55; } } h.alarme = max(0, h.alarme - dt * .8); h.rouge = vers(h.rouge, h.alarme > 0 ? 1 : 0, 9, dt);
  }
  /** Les petits gestes viennent seuls, espacés, et jamais quand elle dort. Un clic prend toujours la main. */
  function gestes() {
    h.p = pose(); if (!geste && h.t > tic) { if (M.tics.length && h.som < .1 && h.ne > 2) geste = { G: M.tics[floor(random() * M.tics.length)], t: h.t, tour: false }; tic = h.t + (7 + random() * 9) * (1 + h.niv) / (.6 + allant * .4); } if (!geste) return;
    const q = (h.t - geste.t) / geste.G.d; if (q >= 1) { geste = null; return; } geste.G.f(h.p, q, h); if (geste.tour && !M.ouverts) h.joie = max(h.joie, q < .8 ? .6 : 0); if (h.p.k) h.k = max(h.k, h.p.k);
  }
  function bouge(dt: number, n: number) {
    h.t += dt; h.ne += dt; h.ecl = h.ecl > .02 ? h.ecl * exp(-dt * 6) : 0; h.gl = max(0, h.gl - dt * 3.2); h.coup = h.coup * exp(-dt * 7); h.joie = max(0, h.joie - dt * 1.1); h.abV = vers(h.abV, h.ab, 8, dt); h.surp = max(0, h.surp - dt * 1.5); h.conc = vers(h.conc, n - dernTouche < 1000 ? 1 : 0, n - dernTouche < 1000 ? 10 : 4, dt);
    const seul = n - dernGeste > 3500, actif = n - dernSon < 45000 || n - dernGeste < 45000; h.som = vers(h.som, actif ? 0 : 1, actif ? 9 : 1.2, dt); const reve = seul ? 1 : 0, c = son.joue ? sin(h.temps * PI) : sin(h.t * .7);
    h.tx = vers(h.tx, reve ? c * .28 * (1 - h.som) + sin(h.t * .43) * .3 * (1 - h.niv) : regX, 7, dt); h.ty = vers(h.ty, reve ? sin(h.t * .37) * .25 : regY, 7, dt); if (sobre) { h.oeil = 1; h.surp = h.rot = h.x = h.y = 0; return; } gestes();
    h.hoche = vers(h.hoche, h.bat, 26, dt); h.resp = sin(h.t * 1.7 * (.6 + allant * .4)); h.x = vers(h.x, son.joue ? c * 5 * aD * h.niv : 0, 10, dt); h.saut = max(0, h.saut - dt * 1.7); h.y = h.hoche * 9 * aH + sin(h.t * 1.7) * 1.4 + h.som * 4 - sin(borne(h.saut) * PI) * 20 * aS; h.rot = vers(h.rot, (son.joue ? c * .07 * aD * h.niv : 0) + h.tx * .05 * aP * (1 + h.conc * .8) + sin(h.t * .8) * .012 + (h.joie > .3 ? sin(h.t * 24) * .035 : 0) + h.som * .05, 14, dt);
    if (h.t > h.clin) { h.clinT = h.t; h.clin = h.t + (random() < .16 ? .22 : (2 + random() * 4.5) / (.5 + allant * .5)); } const q = (h.t - h.clinT) / .17; h.oeil = min(q < 1 ? abs(q * 2 - 1) : 1, 1 - h.som) * (h.ne < .5 ? 0 : 1) * (1 - h.abV * .45) * (M.tour ? 1 : 1 - h.conc * .26);
    for (const i of [0, 1]) { h.ore[i] = vers(h.ore[i], h.coup * 1.4 + (sin(h.t * (1.1 + i * .37) + i * 2) > .985 ? 1.6 : 0) + h.joie, 18, dt); }
    // étincelles : le contour crache avec la voix, les aigus font de la poussière
    const deb = (h.niv > .08 ? h.vite * (scene ? 70 : 34) + h.aigu * (scene ? 60 : 24) : 0) * (niveau ? 1 : .5) * (1 - h.abV); for (let k = deb * dt; random() < k; k--) { const [a, b] = SOURCES[floor(random() * SOURCES.length)], dx = a - CX, dy = b - CY, l = hypot(dx, dy), f = 24 + random() * 90 * h.vite; etincelle(a + h.x, b + h.y, dx / l * f + (random() - .5) * 30, dy / l * f - 26 - random() * 30, 1.6 + random() * (3 + h.vite * 6), .7 + random() * 1.5); }
    if (scene && niveau && random() < dt * 9) etincelle(CX + (random() - .5) * 700, 240, (random() - .5) * 14, -16 - random() * 40, 1 + random() * 2.6, 4 + random() * 3);
    for (let i = P.length; i--;) { const p = P[i]; p.v += dt; if (p.v > p.d) { P[i] = P[P.length - 1]; P.pop(); continue; } p.vx += sin(p.y * .03 + h.t * 1.6) * 40 * dt; p.vy += cos(p.x * .03 + h.t * 1.3) * 26 * dt; const f = exp(-dt * 1.7); p.vx *= f; p.vy *= f; p.x += p.vx * dt; p.y += p.vy * dt; p.r += p.w * dt; }
    while (ondes.length && h.t - ondes[0].t > 1.5) ondes.shift();
  }

  function taille() {
    const w = hote.clientWidth, x = hote.clientHeight, d = min(niveau === 2 ? 2 : niveau ? 1.25 : 1.5, devicePixelRatio || 1); if (w === W && x === H && d === dpr && ecran.width) return !!w && !!x; W = w; H = x; dpr = d; if (!w || !x) return false; ecran.width = Math.round(w * d); ecran.height = Math.round(x * d);
    ech = scene ? min(x * .58 / 226, w * .55 / 320) : min(w / 292, x / 236); cx = w / 2; cy = scene ? x * .485 : x / 2; atl.width = 2 * Math.ceil(BOITE.l * ech * d); atl.height = Math.ceil(BOITE.h * ech * d); gl?.taille(ecran.width, ecran.height); return true;
  }
  function calques() { const k = ech * dpr, l = atl.width / 2; ax.setTransform(1, 0, 0, 1, 0, 0); ax.clearRect(0, 0, atl.width, atl.height); ([M.plein, M.brille] as const).forEach((f, i) => { ax.save(); ax.beginPath(); ax.rect(i * l, 0, l, atl.height); ax.clip(); ax.setTransform(k, 0, 0, k, i * l - BOITE.x * k, -BOITE.y * k); f(ax, h); ax.restore(); }); }
  function image() {
    if (!taille()) return; calques(); const k = ech * dpr, X = (cx - (CX - BOITE.x) * ech) * dpr, Y = (cy - (CY - BOITE.y) * ech) * dpr, l = atl.width / 2;
    if (gl) { P.forEach((p, i) => { const q = p.v / p.d, a = min(1, p.v * 8) * (1 - q * q), o = i * PAS; buf[o] = (cx + (p.x - CX) * ech) * dpr; buf[o + 1] = (cy + (p.y - CY) * ech) * dpr; buf[o + 2] = p.s * k * 3.2; buf[o + 3] = p.r; buf[o + 4] = p.c[0] * a; buf[o + 5] = p.c[1] * a; buf[o + 6] = p.c[2] * a; buf[o + 7] = a; });
      gl.rend({ atl, boite: [X, Y, l, atl.height], c: [cx * dpr, (cy + h.y * ech * .4) * dpr, k], h, ondes: ondes.map(o => { const a = h.t - o.t; return [30 + a * 420, o.f * exp(-a * 3.4)]; }), pts: buf, n: P.length }); return; }
    const c = sx!; c.setTransform(1, 0, 0, 1, 0, 0); c.globalCompositeOperation = 'source-over'; const g = c.createRadialGradient(cx * dpr, cy * dpr, 0, cx * dpr, cy * dpr, max(ecran.width, ecran.height) * .62); g.addColorStop(0, mele('#120B2E', '#3A1A7A', h.niv * .7)); g.addColorStop(1, '#07060D'); c.fillStyle = g; c.fillRect(0, 0, ecran.width, ecran.height);
    c.globalCompositeOperation = 'lighter'; c.setTransform(k, 0, 0, k, X - BOITE.x * k, Y - BOITE.y * k); for (const o of ondes) { const a = h.t - o.t; c.beginPath(); c.arc(CX, CY, 30 + a * 420, 0, TAU); c.strokeStyle = M.neon[1]; c.lineWidth = 3; c.globalAlpha = borne(o.f * exp(-a * 3.4)); c.stroke(); } c.save(); c.strokeStyle = M.neon[1]; c.lineWidth = 15; c.lineJoin = 'round'; c.globalAlpha = borne(.1 + h.niv * .4 + h.coup * .3) * (1 - h.som * .8) * (1 - h.abV * .8); M.halo(c, h); c.restore();
    c.setTransform(1, 0, 0, 1, 0, 0); c.globalAlpha = 1; c.globalCompositeOperation = 'source-over'; c.drawImage(atl, 0, 0, l, atl.height, X, Y, l, atl.height); c.globalCompositeOperation = 'lighter'; c.drawImage(atl, l, 0, l, atl.height, X, Y, l, atl.height);
    c.setTransform(k, 0, 0, k, X - BOITE.x * k, Y - BOITE.y * k); for (const p of P) { c.globalAlpha = min(1, p.v * 8) * (1 - p.v / p.d); c.fillStyle = `rgb(${p.c.map(v => Math.round(v * 255)).join()})`; etoile(c, p.x, p.y, p.s, p.r); c.fill(); }
  }

  let dit = ''; const vif = (n: number) => n - son.q < 400 && son.pk > 1e-4 || P.length > 0 || ondes.length > 0 || h.ne < 1.2 || n - dernGeste < 1500 || h.rouge > .02 || h.joie > 0 || geste !== null || h.conc > .02 || h.surp > 0;
  /** 60 images par seconde quand ça sonne, 15 au repos, 8 quand il dort : au calme, l'ordinateur se repose. */
  function tour(n: number) {
    if (fini) return; const live = vif(n), d = n - der, pas = live ? (leger() ? 30 : 14) : h.som > .9 ? 120 : 64; if (d >= pas - 2) { const dt = min(.1, d / 1000); if (live && niveau > 0 && der && d < 400) { somme += d; if (++vues >= 90) { lentes = somme / vues > (leger() ? 48 : 27) ? lentes + 1 : 0; vues = somme = 0; if (lentes >= 2 && force() === null) { lentes = 0; monte(niveau - 1); } } } der = n; ecoute(dt, n); bouge(dt, n); image(); const e = h.som > .6 ? 'dort' : h.k > .25 ? 'chante' : h.conc > .5 ? 'regle' : 'ecoute'; if (e !== dit) hote.dataset.etat = dit = e; }
    if (live && !leger()) anim = requestAnimationFrame(tour); else minut = setTimeout(() => { anim = requestAnimationFrame(tour); }, live ? 24 : pas - 10);
  }
  const reveille = () => { if (minut) { clearTimeout(minut); minut = 0; cancelAnimationFrame(anim); anim = requestAnimationFrame(tour); } };
  const souris = (e: PointerEvent) => { dernGeste = performance.now(); const r = hote.getBoundingClientRect(); regX = borne((e.clientX - r.left - r.width / 2) / 420, -1, 1); regY = borne((e.clientY - r.top - r.height / 2) / 260, -1, 1); }; addEventListener('pointermove', souris, { passive: true });
  const ro = new ResizeObserver(() => { reveille(); }); ro.observe(hote); anim = requestAnimationFrame(tour);
  return {
    caresse() { dernGeste = performance.now(); h.som = 0; h.joie = M.ouverts && !sobre ? 0 : 1; h.saut = sobre || M.pose ? 0 : 1; if (M.tour && !sobre) geste = { G: M.tour, t: h.t, tour: true }; if (!sobre) { h.coup = .7; onde(.8); gerbe(scene ? 90 : 46, 1); } reveille(); },
    coup(c, f = 1) { dernGeste = performance.now(); if (!sobre) { h.surp = .9 * f; h.coup = .8 * f; h.gl = max(h.gl, .5 * f); h.ecl = f; onde(f); gerbe(floor((scene ? 120 : 54) * f), 1, c ? rvb(c) : undefined); } reveille(); },
    touche() { dernTouche = dernGeste = performance.now(); reveille(); },
    coupe(o) { h.ab = o ? 1 : 0; dernGeste = performance.now(); reveille(); },
    fin() { fini = true; clearTimeout(minut); cancelAnimationFrame(anim); removeEventListener('pointermove', souris); ro.disconnect(); gl?.fin(); ecran.remove(); },
  };
}

/** Un portrait fixe, pour la galerie : dessiné une fois, il ne coûte plus rien. */
export function portrait(e: HTMLCanvasElement, M: Mascotte) {
  const w = e.clientWidth, x = e.clientHeight; if (!w || !x) return; const d = min(2, devicePixelRatio || 1), c = e.getContext('2d')!, a = document.createElement('canvas'), ax = a.getContext('2d')!, h = humeur(), k = min(w / 292, x / 236) * d; e.width = Math.round(w * d); e.height = Math.round(x * d); a.width = Math.ceil(BOITE.l * k); a.height = Math.ceil(BOITE.h * k); h.ne = 3; h.t = 1.2; h.niv = .3; h.vite = .3; for (let i = 0; i < 24; i++) h.ba[i] = .2 + .22 * abs(sin(i * 1.7));
  const X = e.width / 2 - (CX - BOITE.x) * k, Y = e.height / 2 - (CY - BOITE.y) * k, g = c.createRadialGradient(e.width / 2, e.height / 2, 0, e.width / 2, e.height / 2, max(e.width, e.height) * .62); g.addColorStop(0, '#1A1040'); g.addColorStop(1, '#07060D'); c.fillStyle = g; c.fillRect(0, 0, e.width, e.height);
  for (const f of [M.plein, M.brille]) { ax.setTransform(1, 0, 0, 1, 0, 0); ax.clearRect(0, 0, a.width, a.height); ax.setTransform(k, 0, 0, k, -BOITE.x * k, -BOITE.y * k); f(ax, h); c.globalCompositeOperation = f === M.brille ? 'lighter' : 'source-over'; c.drawImage(a, X, Y); if (f === M.brille) { c.filter = `blur(${5 * k}px)`; c.globalAlpha = .65; c.drawImage(a, X, Y); } }
}

// ── Carte graphique ──
type Vue = { atl: HTMLCanvasElement; boite: number[]; c: number[]; h: H; ondes: number[][]; pts: Float32Array; n: number };
type Moteur = { taille: (w: number, h: number) => void; rend: (v: Vue) => void; fin: () => void };
type Toile = { t: WebGLTexture; f: WebGLFramebuffer; w: number; h: number };
function moteur(e: HTMLCanvasElement, niveau: number, scene: boolean, lumieres: number[], forcee: boolean, perdu: () => void): Moteur | null {
  const g = e.getContext('webgl2', { alpha: false, antialias: false, depth: false, stencil: false, powerPreference: 'low-power', preserveDrawingBuffer: false }); if (!g) return null;
  // une carte graphique imitée par le processeur coûterait plus que le dessin simple
  const inf = g.getExtension('WEBGL_debug_renderer_info'), nom = inf ? String(g.getParameter(inf.UNMASKED_RENDERER_WEBGL)) : ''; const rends = () => g.getExtension('WEBGL_lose_context')?.loseContext(); if (!forcee && /swiftshader|llvmpipe|basic render|software/i.test(nom)) { rends(); return null; }
  const prog = (v: string, f: string) => { const p = g.createProgram()!; for (const [t, s] of [[g.VERTEX_SHADER, v], [g.FRAGMENT_SHADER, f]] as const) { const x = g.createShader(t)!; g.shaderSource(x, s); g.compileShader(x); g.attachShader(p, x); } g.linkProgram(p); if (!g.getProgramParameter(p, g.LINK_STATUS)) throw new Error((g.getAttachedShaders(p) ?? []).map(x => g.getShaderInfoLog(x)).join('\n') || 'programme refusé'); const m = new Map<string, WebGLUniformLocation | null>(), u = (n: string) => { if (!m.has(n)) m.set(n, g.getUniformLocation(p, n)); return m.get(n)!; }; return { p, u }; };
  const tete = `#version 300 es\nprecision highp float;\n#define NIVEAU ${niveau}\n#define SCENE ${scene ? 1 : 0}\n`; let lum, echo, flou, comp, pts; try { [lum, echo, flou, comp] = [LUMIERE, ECHO, FLOU, COMPOSE].map(f => prog(SOMMETS, tete + f)); pts = prog(POINTS_V, tete + POINTS_F); } catch (x) { console.warn('Mascotte : ' + (x as Error).message); rends(); return null; }
  const teintes = new Float32Array(lumieres), L = lum!, R = echo!, B = flou!, C = comp!, Q = pts!; const tex = (f: number) => { const t = g.createTexture()!; g.bindTexture(g.TEXTURE_2D, t); for (const [k, v] of [[g.TEXTURE_MIN_FILTER, f], [g.TEXTURE_MAG_FILTER, f], [g.TEXTURE_WRAP_S, g.CLAMP_TO_EDGE], [g.TEXTURE_WRAP_T, g.CLAMP_TO_EDGE]]) g.texParameteri(g.TEXTURE_2D, k, v); return t; };
  const calque = tex(g.LINEAR), bandes = tex(g.LINEAR), octets = new Uint8Array(24), vide = g.createVertexArray(), vao = g.createVertexArray(), vb = g.createBuffer(); g.bindVertexArray(vao); g.bindBuffer(g.ARRAY_BUFFER, vb); g.bufferData(g.ARRAY_BUFFER, NB * PAS * 4, g.DYNAMIC_DRAW); g.enableVertexAttribArray(0); g.vertexAttribPointer(0, 4, g.FLOAT, false, PAS * 4, 0); g.enableVertexAttribArray(1); g.vertexAttribPointer(1, 4, g.FLOAT, false, PAS * 4, 16); g.bindVertexArray(null);
  let T: Record<string, Toile> = {}, w = 0, h = 0, sens = 0, mort = false; const jette = () => { for (const x of Object.values(T)) { g.deleteTexture(x.t); g.deleteFramebuffer(x.f); } T = {}; };
  const hdr = !!g.getExtension('EXT_color_buffer_float') || !!g.getExtension('EXT_color_buffer_half_float'); const toile = (x: number, y: number): Toile => { x = max(2, floor(x)); y = max(2, floor(y)); const t = tex(g.LINEAR); g.texImage2D(g.TEXTURE_2D, 0, hdr ? g.RGBA16F : g.RGBA8, x, y, 0, g.RGBA, hdr ? g.HALF_FLOAT : g.UNSIGNED_BYTE, null); const f = g.createFramebuffer()!; g.bindFramebuffer(g.FRAMEBUFFER, f); g.framebufferTexture2D(g.FRAMEBUFFER, g.COLOR_ATTACHMENT0, g.TEXTURE_2D, t, 0); g.clearColor(0, 0, 0, 1); g.clear(g.COLOR_BUFFER_BIT); return { t, f, w: x, h: y }; };
  const lie = (n: number, t: WebGLTexture) => { g.activeTexture(g.TEXTURE0 + n); g.bindTexture(g.TEXTURE_2D, t); }, cible = (t: Toile | null) => { g.bindFramebuffer(g.FRAMEBUFFER, t?.f ?? null); g.viewport(0, 0, t?.w ?? w, t?.h ?? h); }, plan = () => { g.bindVertexArray(vide); g.drawArrays(g.TRIANGLES, 0, 3); };
  const surPerte = (x: Event) => { x.preventDefault(); if (!mort) { mort = true; perdu(); } }; e.addEventListener('webglcontextlost', surPerte);
  return {
    taille(a, b) { w = a; h = b; jette(); T = { e: toile(w, h), p0: toile(w / 2, h / 2), p1: toile(w / 2, h / 2) }; for (const k of [1, 2, 3]) { T['a' + k] = toile(w / (1 << k), h / (1 << k)); T['b' + k] = toile(w / (1 << k), h / (1 << k)); } },
    rend(v) {
      if (mort || !w) return; const m = v.h, bo = [v.boite[0] / w, v.boite[1] / h, v.boite[2] / w, v.boite[3] / h] as const; g.disable(g.BLEND); g.pixelStorei(g.UNPACK_PREMULTIPLY_ALPHA_WEBGL, true); lie(0, calque); g.texImage2D(g.TEXTURE_2D, 0, g.RGBA, g.RGBA, g.UNSIGNED_BYTE, v.atl); g.pixelStorei(g.UNPACK_PREMULTIPLY_ALPHA_WEBGL, false); g.pixelStorei(g.UNPACK_ALIGNMENT, 1); for (let i = 0; i < 24; i++) octets[i] = m.ba[i] * 255; lie(1, bandes); g.texImage2D(g.TEXTURE_2D, 0, g.R8, 24, 1, 0, g.RED, g.UNSIGNED_BYTE, octets);
      const eteint = (1 - m.som) * (1 - m.abV * .85); g.useProgram(L.p); g.uniform3fv(L.u('T[0]'), teintes); g.uniform1i(L.u('L'), 0); g.uniform1i(L.u('S'), 1); g.uniform4f(L.u('boite'), ...bo); g.uniform2f(L.u('R'), w, h); g.uniform3f(L.u('C'), v.c[0], v.c[1], v.c[2]); g.uniform4f(L.u('m'), m.niv * eteint, m.grave, m.coup, m.t); cible(T.e); plan();
      if (v.n) { g.enable(g.BLEND); g.blendFunc(g.ONE, g.ONE); g.useProgram(Q.p); g.uniform2f(Q.u('R'), w, h); g.bindVertexArray(vao); g.bindBuffer(g.ARRAY_BUFFER, vb); g.bufferSubData(g.ARRAY_BUFFER, 0, v.pts, 0, v.n * PAS); g.drawArrays(g.POINTS, 0, v.n); g.disable(g.BLEND); }
      let avant = T.p0; if (niveau > 1) { const a = sens ? T.p0 : T.p1, b = sens ? T.p1 : T.p0; sens ^= 1; g.useProgram(R.p); lie(0, T.e.t); lie(2, a.t); g.uniform1i(R.u('E'), 0); g.uniform1i(R.u('P'), 2); g.uniform2f(R.u('c'), v.c[0] / w, v.c[1] / h); g.uniform2f(R.u('R'), w, h); g.uniform3f(R.u('m'), m.niv * eteint, m.coup, m.t); cible(b); plan(); avant = b; }
      g.useProgram(B.p); g.uniform1i(B.u('E'), 0); let src = T.e; for (const k of [1, 2, 3]) { const a = T['a' + k], b = T['b' + k]; lie(0, src.t); g.uniform2f(B.u('d'), 1 / a.w, 0); cible(a); plan(); lie(0, a.t); g.uniform2f(B.u('d'), 0, 1 / a.h); cible(b); plan(); src = b; }
      g.useProgram(C.p); g.uniform3fv(C.u('T[0]'), teintes); [calque, bandes, T.e.t, T.b1.t, T.b2.t, T.b3.t, avant.t].forEach((t, i) => lie(i, t)); 'L S E B1 B2 B3 P'.split(' ').forEach((n, i) => g.uniform1i(C.u(n), i)); g.uniform4f(C.u('boite'), ...bo); g.uniform2f(C.u('R'), w, h); g.uniform3f(C.u('C'), v.c[0], v.c[1], v.c[2]); g.uniform4f(C.u('m'), m.niv * eteint, m.grave, m.coup, m.t); g.uniform4f(C.u('n'), m.gl, m.abV, m.rouge, m.temps); const o = new Float32Array(8); v.ondes.forEach((x, i) => { o[i * 2] = x[0]; o[i * 2 + 1] = x[1]; }); g.uniform2fv(C.u('ondes[0]'), o); cible(null); plan();
    },
    fin() { mort = true; e.removeEventListener('webglcontextlost', surPerte); rends(); },
  };
}

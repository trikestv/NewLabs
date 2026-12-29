// Le trait commun à toutes les mascottes : couleurs, étoiles, gueule, casque, éclairs, et ce qu'elles ressentent. Vega (vega.ts) l'a fixé, les autres animaux (animaux.ts) le reprennent.
export type C2 = CanvasRenderingContext2D; export type RVB = [number, number, number];

export const CYAN = '#22D3EE', CLAIR = '#5CF0FF', VIOLET = '#A06BFF', ROSE = '#FF7AC6', VIF = '#FF4FA8', NOIR = '#0D0A1C';
export const { PI, sin, cos, abs, min, max, exp, hypot, floor, random } = Math, TAU = PI * 2;
export const borne = (v: number, a = 0, b = 1) => min(b, max(a, v)), doux = (a: number, b: number, v: number) => { const x = borne((v - a) / (b - a)); return x * x * (3 - 2 * x); };
/** Va vers `b`, à la même allure quelle que soit la cadence d'affichage. */
export const vers = (a: number, b: number, vite: number, dt: number) => a + (b - a) * (1 - exp(-vite * dt));
export const rvb = (h: string): RVB => { const n = parseInt(h.replace('#', '').slice(0, 6), 16); return [(n >> 16) / 255, ((n >> 8) & 255) / 255, (n & 255) / 255]; };
export const mele = (a: string, b: string, k: number) => { const x = rvb(a), y = rvb(b); return `rgb(${x.map((v, i) => Math.round((v + (y[i] - v) * k) * 255)).join()})`; };
export const calme = () => matchMedia('(prefers-reduced-motion: reduce)').matches || document.documentElement.classList.contains('calm');

/** Le dessin tient dans 320 × 226 ; les calques débordent pour laisser passer les éclairs et les oreilles. */
export const CX = 160, CY = 116, BOITE = { x: -50, y: -45, l: 420, h: 300 };
export const etoile = (c: C2, x: number, y: number, r: number, a: number, creux = .34) => { c.beginPath(); for (let i = 0; i < 8; i++) { const q = i % 2 ? r * creux : r, b = a + i * PI / 4; c.lineTo(x + sin(b) * q, y - cos(b) * q); } c.closePath(); };
/** La même étoile, à `n` branches. */
export const astre = (c: C2, x: number, y: number, r: number, a: number, n: number, creux: number) => { c.beginPath(); for (let i = 0; i < n * 2; i++) { const q = i % 2 ? r * creux : r, b = a + i * PI / n; c.lineTo(x + sin(b) * q, y - cos(b) * q); } c.closePath(); };
/** Recopie en miroir : le chat est dessiné d'un côté, puis de l'autre. */
export const deux = (c: C2, f: (droite: 0 | 1) => void) => { f(0); c.save(); c.transform(-1, 0, 0, 1, 320, 0); f(1); c.restore(); };

/** Ce qu'un geste change, le temps qu'il dure. Au repos, tout est à zéro et les yeux sont grands ouverts. */
export function pose() { return { x: 0, y: 0, rot: 0, /** tour complet autour du centre de la tête */ tourne: 0, sx: 0, sy: 0, /** ouverture des yeux : gauche, droite */ o: [1, 1], gx: 0, gy: 0, k: 0, langue: 0, ore: [0, 0], joue: 0, /** à la libre disposition de chaque animal */ z: 0 }; }
export type Pose = ReturnType<typeof pose>;
/** Ce que ressent une mascotte. */
export function humeur() { return { t: 0, ne: 0, niv: 0, vite: 0, grave: 0, graveL: 0, aigu: 0, voix: 0, voixH: 0, voixB: 0, k: 0, f: 0, ba: new Float32Array(24), temps: 0, bat: 0, hoche: 0, x: 0, y: 0, tx: 0, ty: 0, rot: 0, saut: 0, joie: 0, rouge: 0, ecl: 0, gl: 0, coup: 0, som: 0, ab: 0, abV: 0, oeil: 1, clin: 1.5, clinT: 0, ore: [0, 0], alarme: 0, /** On règle un effet : elle se concentre. */ conc: 0, /** Un son ou un effet qu'elle n'attendait pas. */ surp: 0, /** Souffle : -1 à 1. */ resp: 0, /** Écart que le geste en cours ajoute à la pose de base. */ p: pose() }; }
export type H = ReturnType<typeof humeur>;

/** La bouche mime : grande ouverte sur une voyelle, étirée sur les sons clairs, ronde sur les sons sourds. */
export function gueule(c: C2, h: H) { const b = 3 + h.k * 25; c.beginPath(); c.moveTo(140, 173); c.bezierCurveTo(147, 181, 156, 180, 160, 171); c.bezierCurveTo(164, 180, 173, 181, 180, 173); c.bezierCurveTo(181 + h.k * 4, 176 + b * .75, 172, 176 + b, 160, 176 + b); c.bezierCurveTo(148, 176 + b, 139 - h.k * 4, 176 + b * .75, 140, 173); c.closePath(); }
export const largeur = (c: C2, h: H) => { const s = 1 + h.k * (h.f > 0 ? h.f * .3 : h.f * .34); c.translate(160, 0); c.scale(s, 1); c.translate(-160, 0); };

/** Un écouteur du casque, à gauche ; le droit se dessine en miroir. */
export function ecouteur(c: C2, h: H, d: 0 | 1, X = 58, Y = 130, r = 30) { const s = 1 + (d ? -1 : 1) * h.tx * .09, x = X - (d ? -1 : 1) * h.tx * 4; c.save(); c.translate(x, Y); c.scale(s, s); const m = c.createRadialGradient(-8, -10, 2, 0, 0, r + 2); m.addColorStop(0, '#3A2D72'); m.addColorStop(.6, '#151030'); m.addColorStop(1, '#080612'); c.fillStyle = m; c.beginPath(); c.arc(0, 0, r, 0, TAU); c.fill(); c.strokeStyle = '#33275F'; c.lineWidth = 6; c.stroke(); c.restore(); }
/** Ses anneaux : le vrai spectre, des graves aux aigus. `A` est l'éclat du moment. */
export function anneaux(c: C2, h: H, d: 0 | 1, A: number, veille: number, X = 58, Y = 130, r = 30, cou: readonly string[] = [ROSE, VIOLET, CYAN]) { const n = h.niv, q = r / 30, s = 1 + (d ? -1 : 1) * h.tx * .09; c.save(); c.translate(X - (d ? -1 : 1) * h.tx * 4, Y); c.scale(s * q, s * q); c.globalAlpha = 1; c.globalCompositeOperation = 'destination-out'; c.beginPath(); c.arc(0, 0, 32, 0, TAU); c.fill(); c.globalCompositeOperation = 'source-over'; c.globalAlpha = A * (.8 + n * .2) + veille; c.strokeStyle = cou[1]; c.lineWidth = 3; c.beginPath(); c.arc(0, 0, 30, 0, TAU); c.stroke(); c.rotate(h.t * .5 + h.temps * .4); c.lineWidth = 2.6; for (let i = 0; i < 24; i++) { const v = h.ba[i], a = i * TAU / 24; c.strokeStyle = cou[floor(i / 8)]; c.beginPath(); c.moveTo(cos(a) * 14, sin(a) * 14); c.lineTo(cos(a) * (15 + v * 11.5), sin(a) * (15 + v * 11.5)); c.stroke(); } c.rotate(-h.t * 1.1 - h.temps * .4); c.fillStyle = '#fff'; etoile(c, 0, 0, 8 + h.grave * 4 + h.coup * 4, 0, .42); c.fill(); c.restore(); }

/** Un éclair brisé entre deux points. */
export function eclair(c: C2, x0: number, y0: number, x1: number, y1: number, amp: number) { let L: [number, number][] = [[x0, y0], [x1, y1]]; for (let a = amp; a > 1.6; a *= .52) L = L.flatMap((p, i) => { const s = L[i + 1]; if (!s) return [p]; const dx = s[0] - p[0], dy = s[1] - p[1], l = hypot(dx, dy) || 1, k = (random() - .5) * 2 * a; return [p, [(p[0] + s[0]) / 2 - dy / l * k, (p[1] + s[1]) / 2 + dx / l * k] as [number, number]]; }); c.beginPath(); L.forEach(p => c.lineTo(p[0], p[1])); return L; }
/** L'arc entre les deux écouteurs, puis vers le haut et les côtés quand ça tape vraiment. (`x`, `y`) : écouteur gauche ; (`hx`, `hy`) : pointe de l'oreille gauche. */
export function eclairs(c: C2, h: H, x = 58, y = 130, hx = 84, hy = 24, cou: readonly string[] = [ROSE, VIOLET, CYAN]) { if (h.ecl <= .02) return; const L: [number, number, number, number, number][] = [[x, y - 26, 320 - x, y - 26, 74]]; if (h.ecl > .5) L.push([hx, hy, x, y - 30, 22], [320 - hx, hy, 320 - x, y - 30, 22]); if (h.ecl > .7) L.push([x - 24, y - 12, -40 + random() * 20, 40 + random() * 120, 26], [344 - x, y - 12, 340 + random() * 20, 40 + random() * 120, 26]); L.forEach((e, i) => { c.save(); if (!i) c.translate(0, -h.ecl * 34); eclair(c, ...e); c.globalAlpha = h.ecl * .5; c.strokeStyle = i ? cou[0] : cou[2]; c.lineWidth = 5; c.stroke(); c.globalAlpha = h.ecl; c.strokeStyle = '#fff'; c.lineWidth = 1.7; c.stroke(); c.restore(); }); }
/** Les « Z » du sommeil. */
export function ronfle(c: C2, h: H, cou = VIOLET) { if (h.som > .6) for (let i = 0; i < 2; i++) { const p = (h.t * .18 + i / 2) % 1, x = 250 + p * 26 + sin(p * 7) * 5, y = 48 - p * 78, s = 4 + p * 5; c.globalAlpha = sin(p * PI) * .8 * doux(.6, 1, h.som); c.strokeStyle = cou; c.lineWidth = 2.6; c.beginPath(); c.moveTo(x - s, y - s); c.lineTo(x + s, y - s); c.lineTo(x - s, y + s); c.lineTo(x + s, y + s); c.stroke(); } }

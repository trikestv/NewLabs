// Vega, le chat du plugin : il écoute la sortie, mime la voix et suit le tempo du logiciel.
// Deux temps à chaque image : le chat est dessiné en deux calques (ce qui est plein, ce qui brille), puis la carte graphique ajoute fumée, halo, ondes de choc, échos, rayons et particules.
// Sans carte graphique, ou en affichage allégé, les deux calques suffisent.
import { leger } from '../allure.ts'; import { T } from '../store.ts';
import { son } from './pont.ts';
import { COMPOSE, ECHO, FLOU, LUMIERE, POINTS_F, POINTS_V, SOMMETS } from './chat.glsl.ts';

export type Vega = { /** Clic sur le chat. */ caresse: () => void; /** Quelque chose change dans la chaîne : une gerbe de cette couleur. */ coup: (couleur?: string, force?: number) => void; /** Effets coupés : ses néons s'éteignent. */ coupe: (oui: boolean) => void; fin: () => void };
type C2 = CanvasRenderingContext2D; type RVB = [number, number, number];

const CYAN = '#22D3EE', CLAIR = '#5CF0FF', VIOLET = '#A06BFF', ROSE = '#FF7AC6', VIF = '#FF4FA8', NOIR = '#0D0A1C';
const { PI, sin, cos, abs, min, max, exp, hypot, floor, random } = Math, TAU = PI * 2;
const borne = (v: number, a = 0, b = 1) => min(b, max(a, v)), doux = (a: number, b: number, v: number) => { const x = borne((v - a) / (b - a)); return x * x * (3 - 2 * x); };
/** Va vers `b`, à la même allure quelle que soit la cadence d'affichage. */
const vers = (a: number, b: number, vite: number, dt: number) => a + (b - a) * (1 - exp(-vite * dt));
const rvb = (h: string): RVB => { const n = parseInt(h.replace('#', '').slice(0, 6), 16); return [(n >> 16) / 255, ((n >> 8) & 255) / 255, (n & 255) / 255]; };
const mele = (a: string, b: string, k: number) => { const x = rvb(a), y = rvb(b); return `rgb(${x.map((v, i) => Math.round((v + (y[i] - v) * k) * 255)).join()})`; };
const calme = () => matchMedia('(prefers-reduced-motion: reduce)').matches || document.documentElement.classList.contains('calm');

/** Le dessin tient dans 320 × 226 ; les calques débordent pour laisser passer les éclairs et les oreilles. */
const CX = 160, CY = 116, BOITE = { x: -50, y: -45, l: 420, h: 300 };
const chemins = {
  arceau: new Path2D('M60 116C54 -10 266 -10 260 116'), oeil: new Path2D('M88 122C100 106 130 110 146 140C138 157 118 160 104 152C94 146 88 136 88 122Z'), sourcil: new Path2D('M84 112C98 98 126 100 148 126'), content: new Path2D('M91 146C98 120 132 120 143 146'), dort: new Path2D('M89 134C100 150 130 154 145 142'),
  moustaches: new Path2D('M94 174L50 184M100 183L62 200'), nez: new Path2D('M153 160H167L160 168Z'), levre: new Path2D('M138 172C146 181 156 180 160 171C164 180 174 181 182 172'), poils: new Path2D('M84 170L74 175M90 178L84 188M80 104L78 116M84 98L83 108M118 194L113 188M132 199L128 192M148 74L151 82M140 73L144 80'),
};
const etoile = (c: C2, x: number, y: number, r: number, a: number, creux = .34) => { c.beginPath(); for (let i = 0; i < 8; i++) { const q = i % 2 ? r * creux : r, b = a + i * PI / 4; c.lineTo(x + sin(b) * q, y - cos(b) * q); } c.closePath(); };
/** Un cœur, la pointe en bas. */
const coeur = (c: C2, x: number, y: number, r: number) => { c.beginPath(); c.moveTo(x, y + r); c.bezierCurveTo(x - r * 1.7, y - r * .1, x - r * .9, y - r * 1.35, x, y - r * .45); c.bezierCurveTo(x + r * .9, y - r * 1.35, x + r * 1.7, y - r * .1, x, y + r); c.closePath(); };
/** Recopie en miroir : le chat est dessiné d'un côté, puis de l'autre. */
const deux = (c: C2, f: (droite: 0 | 1) => void) => { f(0); c.save(); c.transform(-1, 0, 0, 1, 320, 0); f(1); c.restore(); };

/** Ce que Vega ressent. */
function humeur() { return { t: 0, ne: 0, niv: 0, vite: 0, grave: 0, graveL: 0, aigu: 0, voix: 0, voixH: 0, voixB: 0, k: 0, f: 0, ba: new Float32Array(24), temps: 0, bat: 0, hoche: 0, x: 0, y: 0, tx: 0, ty: 0, rot: 0, saut: 0, joie: 0, rouge: 0, ecl: 0, gl: 0, coup: 0, som: 0, ab: 0, abV: 0, oeil: 1, clin: 1.5, clinT: 0, ore: [0, 0], alarme: 0, /** Assez caressé, il le dit : 1 au début, 0 quand c'est fini. */ amour: 0 }; }
type H = ReturnType<typeof humeur>;

/** Contour d'une moitié de tête, du front au menton. Les oreilles, les joues et la mâchoire bougent. */
function contour(c: C2, h: H, d: 0 | 1) { const o = h.ore[d], ox = -h.som * 16 + o * 5, oy = h.som * 13 - o * 6 - h.niv * 2, j = h.k * 3 + h.coup * 5, m = h.k * 7;
  c.beginPath(); c.moveTo(160, 68); c.bezierCurveTo(148, 67, 138, 68, 130, 71); c.lineTo(91 + ox, 25 + oy); c.bezierCurveTo(86 + ox, 20 + oy, 79 + ox, 22 + oy, 78 + ox, 29 + oy); c.lineTo(72, 94); c.bezierCurveTo(67, 108, 66, 126, 69, 142); c.bezierCurveTo(71, 153, 74, 160, 79, 166); c.lineTo(62 - j, 177); c.lineTo(86, 179); c.lineTo(81 - j * .7, 194 + j * .4); c.lineTo(104, 191 + m * .4); c.bezierCurveTo(120, 201 + m * .8, 140, 206 + m, 160, 206 + m); return [ox, oy] as const; }
function interieur(c: C2, ox: number, oy: number) { const x = 90 + ox * .8, y = 45 + oy * .8; c.beginPath(); c.moveTo(116, 76); c.lineTo(x, y); c.lineTo(85, 88); c.bezierCurveTo(94, 81, 104, 77, 116, 76); c.closePath(); return [x, y] as const; }
/** La bouche mime : grande ouverte sur une voyelle, étirée sur les sons clairs, ronde sur les sons sourds. */
function gueule(c: C2, h: H) { const b = 3 + h.k * 25; c.beginPath(); c.moveTo(140, 173); c.bezierCurveTo(147, 181, 156, 180, 160, 171); c.bezierCurveTo(164, 180, 173, 181, 180, 173); c.bezierCurveTo(181 + h.k * 4, 176 + b * .75, 172, 176 + b, 160, 176 + b); c.bezierCurveTo(148, 176 + b, 139 - h.k * 4, 176 + b * .75, 140, 173); c.closePath(); }
const largeur = (c: C2, h: H) => { const s = 1 + h.k * (h.f > 0 ? h.f * .3 : h.f * .34); c.translate(160, 0); c.scale(s, 1); c.translate(-160, 0); };
const place = (c: C2, h: H) => { c.translate(CX + h.x, CY + h.y + 74); c.rotate(h.rot); const e = 1 + h.coup * .05, a = h.hoche * .03; c.scale(e + a * .7, e - a); c.translate(-CX, -CY - 74); };

/** Calque plein : pelage, casque, gueule. */
function plein(c: C2, h: H) {
  c.save(); place(c, h); c.lineJoin = c.lineCap = 'round'; const px = h.tx * 8, py = h.ty * 5;
  c.save(); c.translate(-h.tx * 3, 0); c.strokeStyle = NOIR; c.lineWidth = 16; c.stroke(chemins.arceau); c.strokeStyle = '#2A2150'; c.lineWidth = 6; c.stroke(chemins.arceau); c.restore();
  const poil = c.createRadialGradient(150, 56, 10, 160, 120, 130); poil.addColorStop(0, '#2B2056'); poil.addColorStop(.45, '#140F2A'); poil.addColorStop(1, '#090714');
  deux(c, d => { contour(c, h, d); c.lineTo(163, 210 + h.k * 7); c.lineTo(163, 68); c.closePath(); c.fillStyle = poil; c.fill(); });
  deux(c, d => { const o = contour(c, h, d), [x, y] = interieur(c, o[0] + (d ? 1 : -1) * px * .3, o[1]); const g = c.createLinearGradient(0, 40, 0, 90); g.addColorStop(0, '#B2438E'); g.addColorStop(1, '#4A1650'); c.fillStyle = g; c.fill(); c.beginPath(); c.moveTo(116, 76); c.lineTo(x, y); c.lineTo(x - 2, y + 15); c.lineTo(106, 78); c.closePath(); c.fillStyle = '#5A2CB0'; c.fill(); c.strokeStyle = '#2E2459'; c.lineWidth = 2; c.stroke(chemins.poils); });
  c.save(); c.translate(px, py); c.strokeStyle = '#33285F'; c.lineWidth = 5.5; c.beginPath(); for (const [a, b, x, y] of RAIES) { c.moveTo(a, b); c.lineTo(x, y); } c.stroke();
  const ouv = max(.03, h.oeil); if (h.joie < .35 && h.som < .6) deux(c, d => { c.save(); if (d) c.translate(-px * 2, 0); c.translate(117, 138); c.scale(1, ouv * (1 + h.k * .07)); c.translate(-117, -138); const g = iris(c, h); c.strokeStyle = '#05030B'; c.lineWidth = 5; c.stroke(chemins.oeil); c.fillStyle = '#041720'; c.fill(chemins.oeil); c.globalAlpha = borne((h.ne - .45) * 3) * (1 - h.abV * .6); c.fillStyle = g; c.fill(chemins.oeil); c.restore(); });
  c.translate(px * .5, py * .5);
  if (h.k > .03) { c.save(); largeur(c, h); gueule(c, h); c.save(); c.clip(); c.fillStyle = '#26041A'; c.fillRect(120, 160, 80, 70); c.fillStyle = '#D93A86'; c.beginPath(); c.ellipse(160, 182 + h.k * 25, 15, 4 + h.k * 9, 0, 0, TAU); c.fill(); c.fillStyle = '#F58BBD'; c.beginPath(); c.ellipse(156, 180 + h.k * 23, 5, 1 + h.k * 2.4, 0, 0, TAU); c.fill(); c.restore(); c.restore(); }
  c.fillStyle = '#fff'; const q = h.k * 3; c.beginPath(); c.moveTo(143, 177); c.lineTo(148, 188 + q); c.lineTo(153, 178); c.moveTo(167, 178); c.lineTo(172, 188 + q); c.lineTo(177, 177); c.fill();
  c.strokeStyle = '#C9BFFF'; c.lineWidth = 3; c.stroke(chemins.levre); c.fillStyle = c.strokeStyle = '#F06DB6'; c.fill(chemins.nez); c.stroke(chemins.nez); c.restore();
  deux(c, d => { const s = 1 + (d ? -1 : 1) * h.tx * .09, x = 58 - (d ? -1 : 1) * h.tx * 4; c.save(); c.translate(x, 130); c.scale(s, s); const m = c.createRadialGradient(-8, -10, 2, 0, 0, 32); m.addColorStop(0, '#3A2D72'); m.addColorStop(.6, '#151030'); m.addColorStop(1, '#080612'); c.fillStyle = m; c.beginPath(); c.arc(0, 0, 30, 0, TAU); c.fill(); c.strokeStyle = '#33275F'; c.lineWidth = 6; c.stroke(); c.restore(); });
  c.restore();
}
/** Du bleu pétrole au cyan ; au rose quand le son sature. */
const iris = (c: C2, h: H) => { const g = c.createLinearGradient(0, 106, 0, 158); g.addColorStop(0, mele('#0B4B66', '#5E0C33', h.rouge)); g.addColorStop(.55, mele('#1FA5C4', '#D12A76', h.rouge)); g.addColorStop(1, mele(CLAIR, '#FF7AB8', h.rouge)); return g; };
const RAIES = [[160, 78, 160, 104], [146, 79, 150, 98], [174, 79, 170, 98], [132, 82, 139, 95], [188, 82, 181, 95]] as const;

/** Un éclair brisé entre deux points. */
function eclair(c: C2, x0: number, y0: number, x1: number, y1: number, amp: number) { let L: [number, number][] = [[x0, y0], [x1, y1]]; for (let a = amp; a > 1.6; a *= .52) L = L.flatMap((p, i) => { const s = L[i + 1]; if (!s) return [p]; const dx = s[0] - p[0], dy = s[1] - p[1], l = hypot(dx, dy) || 1, k = (random() - .5) * 2 * a; return [p, [(p[0] + s[0]) / 2 - dy / l * k, (p[1] + s[1]) / 2 + dx / l * k] as [number, number]]; }); c.beginPath(); L.forEach(p => c.lineTo(p[0], p[1])); return L; }

/** Calque qui brille : néons, yeux, rayures, anneaux du casque, éclairs. */
function brille(c: C2, h: H) {
  const n = h.niv, eteint = (1 - h.som * .62) * (1 - h.abV * .72), nait = borne(h.ne / .7), vacille = h.ne < .9 ? (sin(h.ne * 61) * sin(h.ne * 37) > -.25 ? 1 : .25) : 1, A = eteint * vacille, veille = h.som * .12 * sin(h.t * 1.3);
  c.save(); place(c, h); c.lineJoin = c.lineCap = 'round'; const px = h.tx * 8, py = h.ty * 5; const neon = c.createLinearGradient(0, 20, 0, 210), gl = .5 + .1 * sin(h.t * .9); neon.addColorStop(0, ROSE); neon.addColorStop(gl - .06, VIOLET); neon.addColorStop(1, CYAN);
  c.save(); c.translate(-h.tx * 3, 0); c.globalAlpha = A * (.7 + n * .3) + veille; c.strokeStyle = neon; c.lineWidth = 3; c.stroke(chemins.arceau); c.setLineDash([22, 420]); c.lineDashOffset = -h.t * 190; c.strokeStyle = '#fff'; c.globalAlpha = A * n * .9; c.lineWidth = 2.4; c.stroke(chemins.arceau); c.restore();
  /* ce qui passe derrière la tête ne brille pas à travers */ c.save(); c.globalCompositeOperation = 'destination-out'; deux(c, d => { contour(c, h, d); c.lineTo(163, 210 + h.k * 7); c.lineTo(163, 68); c.fill(); }); c.restore();
  // le contour, puis un reflet qui le parcourt
  deux(c, d => { contour(c, h, d); c.strokeStyle = neon; c.globalAlpha = A * .92 + veille; c.lineWidth = 3.5 + n * .9 + h.coup * 1.5; if (nait < 1) c.setLineDash([470 * nait, 500]); c.stroke(); if (nait >= 1 && h.som < .5) { c.setLineDash([26, 210]); c.lineDashOffset = -h.t * (60 + n * 60); c.strokeStyle = '#fff'; c.globalAlpha = A * (.25 + n * .7); c.lineWidth = 2; c.stroke(); } c.setLineDash([]); });
  deux(c, d => { const o = contour(c, h, d); interieur(c, o[0] + (d ? 1 : -1) * px * .3, o[1]); c.fillStyle = ROSE; c.globalAlpha = A * (.12 + n * .3); c.fill(); });
  c.save(); c.translate(px, py);
  RAIES.forEach(([a, b, x, y], i) => { const v = borne(h.vite * 3.4 - (i ? i < 3 ? .7 : 1.4 : 0) + h.coup) * A; if (v <= .01) return; c.globalAlpha = v; c.strokeStyle = i ? i < 3 ? VIOLET : ROSE : CLAIR; c.lineWidth = 5.5; c.beginPath(); c.moveTo(a, b); c.lineTo(x, y); c.stroke(); c.strokeStyle = '#fff'; c.globalAlpha = v * .7; c.lineWidth = 2; c.stroke(); });
  deux(c, d => { c.save(); if (d) c.translate(-px * 2, 0); c.globalAlpha = A * .6; c.strokeStyle = VIOLET; c.lineWidth = 3; c.save(); c.translate(116, 110 - h.k * 4 - h.joie * 5); c.rotate(h.rouge * .16); c.translate(-116, -110); c.stroke(chemins.sourcil); c.restore(); c.strokeStyle = CLAIR; c.lineWidth = 2; c.save(); c.translate(97, 179); c.rotate(sin(h.t * 9 + d) * n * .07 - h.k * .05); c.translate(-97, -179); c.stroke(chemins.moustaches); c.restore(); c.restore(); });
  // les yeux
  const ouv = max(.03, h.oeil) * (1 + h.k * .07);
  if (h.som >= .6 || h.joie >= .35) deux(c, d => { c.save(); if (d) c.translate(-px * 2, 0); c.globalAlpha = h.som >= .6 ? .5 + .15 * sin(h.t * 1.3) : A; c.strokeStyle = CLAIR; c.lineWidth = 6; c.stroke(h.som >= .6 ? chemins.dort : chemins.content); c.restore(); });
  else for (const d of [0, 1]) { c.save(); const mx = d ? 203 : 117; c.translate(mx, 138); c.scale(1, ouv); c.translate(-mx, -138); c.save(); if (d) c.transform(-1, 0, 0, 1, 320, 0); c.globalAlpha = A * borne((h.ne - .45) * 3) * (.1 + n * .16); c.fillStyle = iris(c, h); c.fill(chemins.oeil); c.clip(chemins.oeil); c.restore();
    c.save(); c.beginPath(); c.ellipse(mx, 134, 30, 27, 0, 0, TAU); c.clip(); const ex = (d ? 202 : 118) + h.tx * 9, ey = 135 + h.ty * 6; c.strokeStyle = '#fff'; c.lineWidth = .9; c.globalAlpha = A * .16; c.beginPath(); for (let i = 0; i < 20; i++) { const a = i * TAU / 20 + h.t * .15; c.moveTo(ex + cos(a) * 9, ey + sin(a) * 9); c.lineTo(ex + cos(a) * 20, ey + sin(a) * 16); } c.stroke();
    c.globalAlpha = A; c.fillStyle = h.amour ? ROSE : '#fff'; if (h.amour) coeur(c, ex, ey, 11 + sin(h.t * 7) * 1.4); else etoile(c, ex, ey, 15.5 * (.52 + h.vite * .5 + h.joie * .3 + h.coup * .3), h.t * .55); c.fill(); c.restore(); c.beginPath(); c.arc((d ? 192 : 106) + h.tx * 4, 126 + h.ty * 3, 5, 0, TAU); c.fillStyle = '#fff'; c.globalAlpha = A; c.fill(); c.restore(); }
  c.translate(px * .5, py * .5); if (h.k > .03) { c.save(); largeur(c, h); gueule(c, h); c.strokeStyle = VIF; c.globalAlpha = A * borne(h.k * 3) * .9; c.lineWidth = 2.4; c.stroke(); c.restore(); } c.globalAlpha = A * .35; c.fillStyle = ROSE; c.fill(chemins.nez); c.restore();
  // les anneaux du casque : le vrai spectre, des graves aux aigus
  deux(c, d => { const s = 1 + (d ? -1 : 1) * h.tx * .09; c.save(); c.translate(58 - (d ? -1 : 1) * h.tx * 4, 130); c.scale(s, s); c.globalAlpha = 1; c.globalCompositeOperation = 'destination-out'; c.beginPath(); c.arc(0, 0, 32, 0, TAU); c.fill(); c.globalCompositeOperation = 'source-over'; c.globalAlpha = A * (.8 + n * .2) + veille; c.strokeStyle = VIOLET; c.lineWidth = 3; c.beginPath(); c.arc(0, 0, 30, 0, TAU); c.stroke(); c.rotate(h.t * .5 + h.temps * .4); c.lineWidth = 2.6; for (let i = 0; i < 24; i++) { const v = h.ba[i], a = i * TAU / 24; c.strokeStyle = i < 8 ? ROSE : i < 16 ? VIOLET : CYAN; c.beginPath(); c.moveTo(cos(a) * 14, sin(a) * 14); c.lineTo(cos(a) * (15 + v * 11.5), sin(a) * (15 + v * 11.5)); c.stroke(); } c.rotate(-h.t * 1.1 - h.temps * .4); c.fillStyle = '#fff'; etoile(c, 0, 0, 8 + h.grave * 4 + h.coup * 4, 0, .42); c.fill(); c.restore(); });
  if (h.ecl > .02) { const L: [number, number, number, number, number][] = [[58, 104, 262, 104, 74]]; if (h.ecl > .5) L.push([84, 24, 58, 100, 22], [236, 24, 262, 100, 22]); if (h.ecl > .7) L.push([34, 118, -40 + random() * 20, 40 + random() * 120, 26], [286, 118, 340 + random() * 20, 40 + random() * 120, 26]); L.forEach((e, i) => { c.save(); if (!i) c.translate(0, -h.ecl * 34); eclair(c, ...e); c.globalAlpha = h.ecl * .5; c.strokeStyle = i ? ROSE : CYAN; c.lineWidth = 5; c.stroke(); c.globalAlpha = h.ecl; c.strokeStyle = '#fff'; c.lineWidth = 1.7; c.stroke(); c.restore(); }); }
  c.restore();
  // ses mots, en néon sous le menton
  if (h.amour) { const q = borne(h.amour * 5) * borne((1 - h.amour) * 12); c.save(); c.textAlign = 'center'; c.textBaseline = 'alphabetic'; c.font = "italic 800 23px 'Inter Variable', Inter, system-ui, sans-serif"; c.lineJoin = 'round'; const m = T('je t’aime', 'I love you'); c.globalAlpha = q * .55; c.strokeStyle = VIF; c.lineWidth = 5; c.strokeText(m, 160, 231); c.globalAlpha = q; c.fillStyle = '#FFE3F3'; c.fillText(m, 160, 231); c.restore(); }
  if (h.som > .6) for (let i = 0; i < 2; i++) { const p = (h.t * .18 + i / 2) % 1, x = 250 + p * 26 + sin(p * 7) * 5, y = 48 - p * 78, s = 4 + p * 5; c.globalAlpha = sin(p * PI) * .8 * doux(.6, 1, h.som); c.strokeStyle = VIOLET; c.lineWidth = 2.6; c.beginPath(); c.moveTo(x - s, y - s); c.lineTo(x + s, y - s); c.lineTo(x - s, y + s); c.lineTo(x + s, y + s); c.stroke(); }
}

/** Points du dessin d'où partent les étincelles. */
const SOURCES = [[78, 26], [242, 26], [58, 130], [262, 130], [66, 178], [254, 178], [84, 194], [236, 194], [130, 71], [190, 71], [160, 208], [110, 200], [210, 200]] as const;
const NB = 700, PAS = 8;

export function vega(hote: HTMLElement, scene: boolean): Vega {
  const h = humeur(), atl = document.createElement('canvas'), ax = atl.getContext('2d')!, sobre = calme(); let ecran!: HTMLCanvasElement, gl: Moteur | null = null, sx: C2 | null = null, fini = false, minut: any = 0, anim = 0, der = 0, W = 0, H = 0, ech = 1, cx = 0, cy = 0, dpr = 1, lentes = 0, vues = 0, somme = 0, dernSon = performance.now(), dernGeste = performance.now(), dernCoup = 0, dernEcl = 0, dernGl = 0, regX = 0, regY = 0;
  const ondes: { t: number; f: number }[] = [], P: { x: number; y: number; vx: number; vy: number; v: number; d: number; s: number; r: number; w: number; c: RVB; /** Dessine un cœur, pas une étoile. */ co?: boolean }[] = []; const buf = new Float32Array(NB * PAS), couleurs = [CYAN, VIOLET, ROSE, '#FFFFFF'].map(rvb);
  /** 2 : tout. 1 : sans fumée, échos ni rayons. 0 : sans carte graphique. */ let niveau = -1; const force = () => { try { const v = localStorage.getItem('nl-vega-niveau'); return v === null ? null : +v; } catch { return null; } };
  const monte = (n: number) => { gl?.fin(); gl = null; sx = null; ecran?.remove(); ecran = document.createElement('canvas'); ecran.setAttribute('aria-hidden', 'true'); if (n > 0) { gl = moteur(ecran, n, scene, force() !== null, () => { if (!fini) monte(0); }); if (!gl) { ecran = document.createElement('canvas'); ecran.setAttribute('aria-hidden', 'true'); n = 0; } } if (!gl) sx = ecran.getContext('2d'); niveau = n; hote.append(ecran); hote.dataset.niveau = String(n); vues = somme = 0; W = 0; };
  monte(force() ?? (leger() ? 1 : 2));

  const etincelle = (x: number, y: number, vx: number, vy: number, s: number, d: number, c?: RVB) => { if (P.length >= NB - 1) P.shift(); P.push({ x, y, vx, vy, v: 0, d, s, r: random() * PI, w: (random() - .5) * 5, c: c ?? couleurs[floor(random() * 4)] }); };
  const gerbe = (n: number, f: number, c?: RVB) => { for (let i = 0; i < n; i++) { const a = random() * TAU, v = (60 + random() * 260) * f; etincelle(CX + cos(a) * 90, CY + sin(a) * 74, cos(a) * v, sin(a) * v - 30, 3 + random() * 9, .7 + random() * 1.1, random() < .7 ? c : undefined); } };
  const coeurs = (n: number) => { for (let i = 0; i < n; i++) { if (P.length >= NB - 1) P.shift(); const a = (random() - .5) * 2.4; P.push({ x: CX + a * 74, y: CY + 20 - random() * 60, vx: a * (30 + random() * 50), vy: -70 - random() * 90, v: -random() * .5, d: 1.6 + random() * 1.4, s: 5 + random() * 7, r: a * .25, w: -a * .12, c: rvb(random() < .6 ? VIF : ROSE), co: true }); } };
  const onde = (f: number) => { ondes.push({ t: h.t, f }); if (ondes.length > 4) ondes.shift(); };

  function ecoute(dt: number, n: number) {
    const viv = n - son.q < 300, db = viv && son.pk > 1e-4 ? 20 * Math.log10(son.pk) : -99, nv = borne((db + 44) / 42), ba = son.ba, moy = (a: number, b: number) => { let s = 0; for (let i = a; i < b; i++) s += h.ba[i]; return s / (b - a); };
    for (let i = 0; i < 24; i++) { const v = viv && db > -70 ? ba[i] : 0; h.ba[i] = vers(h.ba[i], v, v > h.ba[i] ? 38 : 9, dt); } h.niv = vers(h.niv, nv, nv > h.niv ? 24 : 5, dt); h.vite = vers(h.vite, nv, nv > h.vite ? 45 : 14, dt); if (nv > .05) dernSon = n;
    const g = moy(0, 5); h.grave = g; h.aigu = moy(19, 24); h.graveL = vers(h.graveL, g, 5, dt);
    // syllabes : la gueule suit la voix entre son creux et sa crête du moment, ce qui la referme entre deux mots même quand la musique continue ; les aigus seuls (s, ch) la serrent
    let m = 0, x = 0, a = 0; if (viv && db > -60) { for (let i = 6; i < 18; i++) { m += ba[i] / 12; x = max(x, ba[i]); } for (let i = 19; i < 24; i++) a += ba[i] / 5; } const u = .55 * m + .45 * x; h.voix = vers(h.voix, u, u > h.voix ? 50 : 30, dt); h.voixH = vers(h.voixH, h.voix, h.voix > h.voixH ? 40 : .9, dt); h.voixB = min(vers(h.voixB, h.voix, h.voix < h.voixB ? 25 : 4, dt), h.voixH * .85);
    const cible = borne((h.voix - h.voixB) / max(h.voixH - h.voixB, .12)) ** 1.3 * doux(.08, .3, h.voixH) * (1 - doux(.05, .3, a - m) * .7); h.k = vers(h.k, cible, cible > h.k ? 38 : 24, dt); h.f = vers(h.f, borne((moy(14, 18) - moy(8, 12)) * 3.2 + .35, -1, 1), 12, dt);
    const tp = son.joue ? son.beat + (viv ? (n - son.q) / 1000 * son.bpm / 60 : 0) : h.temps + dt * .5; h.temps = tp; const fr = tp - floor(tp); h.bat = son.joue ? exp(-fr * 4.5) * doux(.03, .4, h.niv) : 0;
    if (!sobre && g - h.graveL > .1 && g > .34 && n - dernCoup > 340 /* jamais plus de trois éclats par seconde */) { dernCoup = n; const f = borne((g - h.graveL) * 3 + .2); h.coup = max(h.coup, f * .8); onde(f); for (const p of P) { const dx = p.x - CX, dy = p.y - CY, l = hypot(dx, dy) || 1; p.vx += dx / l * f * 150; p.vy += dy / l * f * 150; } if (h.niv > .6) gerbe(floor(4 + f * 12), .55); }
    if (!sobre && nv - h.niv > .16 && nv > .72 && n - dernEcl > 420) { dernEcl = n; h.ecl = 1; }
    if (db > -.05) { h.alarme = 1; if (!sobre && n - dernGl > 1400) { dernGl = n; h.gl = .55; } } h.alarme = max(0, h.alarme - dt * .8); h.rouge = vers(h.rouge, h.alarme > 0 ? 1 : 0, 9, dt);
  }
  function bouge(dt: number, n: number) {
    h.t += dt; h.ne += dt; h.ecl = h.ecl > .02 ? h.ecl * exp(-dt * 6) : 0; h.gl = max(0, h.gl - dt * 3.2); h.coup = h.coup * exp(-dt * 7); h.joie = max(0, h.joie - dt * (h.amour ? 2.4 : 1.1)); if (h.amour) { h.amour = max(0, h.amour - dt / 3.4); if (!h.amour) delete hote.dataset.amour; } h.abV = vers(h.abV, h.ab, 8, dt);
    const seul = n - dernGeste > 3500, actif = n - dernSon < 45000 || n - dernGeste < 45000; h.som = vers(h.som, actif ? 0 : 1, actif ? 9 : 1.2, dt); const reve = seul ? 1 : 0, c = son.joue ? sin(h.temps * PI) : sin(h.t * .7);
    h.tx = vers(h.tx, reve ? c * .28 * (1 - h.som) + sin(h.t * .43) * .3 * (1 - h.niv) : regX, 7, dt); h.ty = vers(h.ty, reve ? sin(h.t * .37) * .25 : regY, 7, dt); if (sobre) { h.oeil = 1; h.rot = h.x = h.y = 0; return; }
    h.hoche = vers(h.hoche, h.bat, 26, dt); h.x = vers(h.x, son.joue ? c * 5 * h.niv : 0, 10, dt); h.saut = max(0, h.saut - dt * 1.7); h.y = h.hoche * 9 + sin(h.t * 1.7) * 1.4 + h.som * 4 - sin(borne(h.saut) * PI) * 20; h.rot = vers(h.rot, (son.joue ? c * .07 * h.niv : 0) + h.tx * .05 + sin(h.t * .8) * .012 + (h.joie > .3 ? sin(h.t * 24) * .035 : 0) + h.som * .05, 14, dt);
    if (h.t > h.clin) { h.clinT = h.t; h.clin = h.t + (random() < .16 ? .22 : 2 + random() * 4.5); } const q = (h.t - h.clinT) / .17; h.oeil = min(q < 1 ? abs(q * 2 - 1) : 1, 1 - h.som) * (h.ne < .5 ? 0 : 1) * (1 - h.abV * .45);
    for (const i of [0, 1]) { h.ore[i] = vers(h.ore[i], h.coup * 1.4 + (sin(h.t * (1.1 + i * .37) + i * 2) > .985 ? 1.6 : 0) + h.joie, 18, dt); }
    // étincelles : le contour crache avec la voix, les aigus font de la poussière
    const deb = (h.niv > .08 ? h.vite * (scene ? 70 : 34) + h.aigu * (scene ? 60 : 24) : 0) * (niveau ? 1 : .5) * (1 - h.abV); for (let k = deb * dt; random() < k; k--) { const [a, b] = SOURCES[floor(random() * SOURCES.length)], dx = a - CX, dy = b - CY, l = hypot(dx, dy), f = 24 + random() * 90 * h.vite; etincelle(a + h.x, b + h.y, dx / l * f + (random() - .5) * 30, dy / l * f - 26 - random() * 30, 1.6 + random() * (3 + h.vite * 6), .7 + random() * 1.5); }
    if (scene && niveau && random() < dt * 9) etincelle(CX + (random() - .5) * 700, 240, (random() - .5) * 14, -16 - random() * 40, 1 + random() * 2.6, 4 + random() * 3);
    for (let i = P.length; i--;) { const p = P[i]; p.v += dt; if (p.v < 0) continue; if (p.v > p.d) { P[i] = P[P.length - 1]; P.pop(); continue; } p.vx += sin(p.y * .03 + h.t * 1.6) * 40 * dt; p.vy += cos(p.x * .03 + h.t * 1.3) * 26 * dt; const f = exp(-dt * 1.7); p.vx *= f; p.vy *= f; p.x += p.vx * dt; p.y += p.vy * dt; p.r += p.w * dt; }
    while (ondes.length && h.t - ondes[0].t > 1.5) ondes.shift();
  }

  function taille() {
    const w = hote.clientWidth, x = hote.clientHeight, d = min(niveau === 2 ? 2 : niveau ? 1.25 : 1.5, devicePixelRatio || 1); if (w === W && x === H && d === dpr && ecran.width) return !!w && !!x; W = w; H = x; dpr = d; if (!w || !x) return false; ecran.width = Math.round(w * d); ecran.height = Math.round(x * d);
    ech = scene ? min(x * .58 / 226, w * .55 / 320) : min(w / 292, x / 236); cx = w / 2; cy = scene ? x * .485 : x / 2; atl.width = 2 * Math.ceil(BOITE.l * ech * d); atl.height = Math.ceil(BOITE.h * ech * d); gl?.taille(ecran.width, ecran.height); return true;
  }
  function calques() { const k = ech * dpr, l = atl.width / 2; ax.setTransform(1, 0, 0, 1, 0, 0); ax.clearRect(0, 0, atl.width, atl.height); ([plein, brille] as const).forEach((f, i) => { ax.save(); ax.beginPath(); ax.rect(i * l, 0, l, atl.height); ax.clip(); ax.setTransform(k, 0, 0, k, i * l - BOITE.x * k, -BOITE.y * k); f(ax, h); ax.restore(); }); }
  function image() {
    if (!taille()) return; calques(); const k = ech * dpr, X = (cx - (CX - BOITE.x) * ech) * dpr, Y = (cy - (CY - BOITE.y) * ech) * dpr, l = atl.width / 2;
    if (gl) { P.forEach((p, i) => { const q = p.v / p.d, a = p.v < 0 ? 0 : min(1, p.v * 8) * (1 - q * q), o = i * PAS; buf[o] = (cx + (p.x - CX) * ech) * dpr; buf[o + 1] = (cy + (p.y - CY) * ech) * dpr; buf[o + 2] = p.s * k * 3.2; buf[o + 3] = p.co ? 1000 + p.r : p.r; buf[o + 4] = p.c[0] * a; buf[o + 5] = p.c[1] * a; buf[o + 6] = p.c[2] * a; buf[o + 7] = a; });
      gl.rend({ atl, boite: [X, Y, l, atl.height], c: [cx * dpr, (cy + h.y * ech * .4) * dpr, k], h, ondes: ondes.map(o => { const a = h.t - o.t; return [30 + a * 420, o.f * exp(-a * 3.4)]; }), pts: buf, n: P.length }); return; }
    const c = sx!; c.setTransform(1, 0, 0, 1, 0, 0); c.globalCompositeOperation = 'source-over'; const g = c.createRadialGradient(cx * dpr, cy * dpr, 0, cx * dpr, cy * dpr, max(ecran.width, ecran.height) * .62); g.addColorStop(0, mele('#120B2E', '#3A1A7A', h.niv * .7)); g.addColorStop(1, '#07060D'); c.fillStyle = g; c.fillRect(0, 0, ecran.width, ecran.height);
    c.globalCompositeOperation = 'lighter'; c.setTransform(k, 0, 0, k, X - BOITE.x * k, Y - BOITE.y * k); for (const o of ondes) { const a = h.t - o.t; c.beginPath(); c.arc(CX, CY, 30 + a * 420, 0, TAU); c.strokeStyle = VIOLET; c.lineWidth = 3; c.globalAlpha = borne(o.f * exp(-a * 3.4)); c.stroke(); } c.save(); place(c, h); c.strokeStyle = VIOLET; c.lineWidth = 15; c.lineJoin = 'round'; c.globalAlpha = borne(.1 + h.niv * .4 + h.coup * .3) * (1 - h.som * .8) * (1 - h.abV * .8); deux(c, d => { contour(c, h, d); c.stroke(); }); c.restore();
    c.setTransform(1, 0, 0, 1, 0, 0); c.globalAlpha = 1; c.globalCompositeOperation = 'source-over'; c.drawImage(atl, 0, 0, l, atl.height, X, Y, l, atl.height); c.globalCompositeOperation = 'lighter'; c.drawImage(atl, l, 0, l, atl.height, X, Y, l, atl.height);
    c.setTransform(k, 0, 0, k, X - BOITE.x * k, Y - BOITE.y * k); for (const p of P) { if (p.v < 0) continue; c.globalAlpha = min(1, p.v * 8) * (1 - p.v / p.d); c.fillStyle = `rgb(${p.c.map(v => Math.round(v * 255)).join()})`; if (p.co) coeur(c, p.x, p.y, p.s); else etoile(c, p.x, p.y, p.s, p.r); c.fill(); }
  }

  /** Les caresses d'affilée ; à la cinquième, il est sous le charme. */ let suite = 0, dernCar = 0;
  let dit = ''; const vif = (n: number) => n - son.q < 400 && son.pk > 1e-4 || P.length > 0 || ondes.length > 0 || h.ne < 1.2 || n - dernGeste < 1500 || h.rouge > .02 || h.joie > 0 || h.amour > 0;
  /** 60 images par seconde quand ça sonne, 15 au repos, 8 quand il dort : au calme, l'ordinateur se repose. */
  function tour(n: number) {
    if (fini) return; const live = vif(n), d = n - der, pas = live ? (leger() ? 30 : 14) : h.som > .9 ? 120 : 64; if (d >= pas - 2) { const dt = min(.1, d / 1000); if (live && niveau > 0 && der && d < 400) { somme += d; if (++vues >= 90) { lentes = somme / vues > (leger() ? 48 : 27) ? lentes + 1 : 0; vues = somme = 0; if (lentes >= 2 && force() === null) { lentes = 0; monte(niveau - 1); } } } der = n; ecoute(dt, n); bouge(dt, n); image(); const e = h.som > .6 ? 'dort' : h.k > .25 ? 'chante' : 'ecoute'; if (e !== dit) hote.dataset.etat = dit = e; }
    if (live && !leger()) anim = requestAnimationFrame(tour); else minut = setTimeout(() => { anim = requestAnimationFrame(tour); }, live ? 24 : pas - 10);
  }
  const reveille = () => { if (minut) { clearTimeout(minut); minut = 0; cancelAnimationFrame(anim); anim = requestAnimationFrame(tour); } };
  const souris = (e: PointerEvent) => { dernGeste = performance.now(); const r = hote.getBoundingClientRect(); regX = borne((e.clientX - r.left - r.width / 2) / 420, -1, 1); regY = borne((e.clientY - r.top - r.height / 2) / 260, -1, 1); }; addEventListener('pointermove', souris, { passive: true });
  const ro = new ResizeObserver(() => { reveille(); }); ro.observe(hote); anim = requestAnimationFrame(tour);
  return {
    caresse() { const n = performance.now(); suite = n - dernCar < 1600 ? suite + 1 : 1; dernCar = n; if (suite >= 5 && !h.amour) { suite = 0; h.amour = 1; hote.dataset.amour = 'oui'; if (!sobre) coeurs(scene ? 46 : 22); } dernGeste = n; h.som = 0; h.joie = 1; h.saut = sobre ? 0 : 1; if (!sobre) { h.coup = .7; onde(.8); gerbe(scene ? 90 : 46, 1); } reveille(); },
    coup(c, f = 1) { dernGeste = performance.now(); if (!sobre) { h.coup = .8 * f; h.gl = max(h.gl, .5 * f); h.ecl = f; onde(f); gerbe(floor((scene ? 120 : 54) * f), 1, c ? rvb(c) : undefined); } reveille(); },
    coupe(o) { h.ab = o ? 1 : 0; dernGeste = performance.now(); reveille(); },
    fin() { fini = true; clearTimeout(minut); cancelAnimationFrame(anim); removeEventListener('pointermove', souris); ro.disconnect(); gl?.fin(); ecran.remove(); },
  };
}

// ── Carte graphique ──
type Vue = { atl: HTMLCanvasElement; boite: number[]; c: number[]; h: H; ondes: number[][]; pts: Float32Array; n: number };
type Moteur = { taille: (w: number, h: number) => void; rend: (v: Vue) => void; fin: () => void };
type Toile = { t: WebGLTexture; f: WebGLFramebuffer; w: number; h: number };
function moteur(e: HTMLCanvasElement, niveau: number, scene: boolean, forcee: boolean, perdu: () => void): Moteur | null {
  const g = e.getContext('webgl2', { alpha: false, antialias: false, depth: false, stencil: false, powerPreference: 'low-power', preserveDrawingBuffer: false }); if (!g) return null;
  // une carte graphique imitée par le processeur coûterait plus que le dessin simple
  const inf = g.getExtension('WEBGL_debug_renderer_info'), nom = inf ? String(g.getParameter(inf.UNMASKED_RENDERER_WEBGL)) : ''; const rends = () => g.getExtension('WEBGL_lose_context')?.loseContext(); if (!forcee && /swiftshader|llvmpipe|basic render|software/i.test(nom)) { rends(); return null; }
  const prog = (v: string, f: string) => { const p = g.createProgram()!; for (const [t, s] of [[g.VERTEX_SHADER, v], [g.FRAGMENT_SHADER, f]] as const) { const x = g.createShader(t)!; g.shaderSource(x, s); g.compileShader(x); g.attachShader(p, x); } g.linkProgram(p); if (!g.getProgramParameter(p, g.LINK_STATUS)) throw new Error((g.getAttachedShaders(p) ?? []).map(x => g.getShaderInfoLog(x)).join('\n') || 'programme refusé'); const m = new Map<string, WebGLUniformLocation | null>(), u = (n: string) => { if (!m.has(n)) m.set(n, g.getUniformLocation(p, n)); return m.get(n)!; }; return { p, u }; };
  const tete = `#version 300 es\nprecision highp float;\n#define NIVEAU ${niveau}\n#define SCENE ${scene ? 1 : 0}\n`; let lum, echo, flou, comp, pts; try { [lum, echo, flou, comp] = [LUMIERE, ECHO, FLOU, COMPOSE].map(f => prog(SOMMETS, tete + f)); pts = prog(POINTS_V, tete + POINTS_F); } catch (x) { console.warn('Vega : ' + (x as Error).message); rends(); return null; }
  const L = lum!, R = echo!, B = flou!, C = comp!, Q = pts!; const tex = (f: number) => { const t = g.createTexture()!; g.bindTexture(g.TEXTURE_2D, t); for (const [k, v] of [[g.TEXTURE_MIN_FILTER, f], [g.TEXTURE_MAG_FILTER, f], [g.TEXTURE_WRAP_S, g.CLAMP_TO_EDGE], [g.TEXTURE_WRAP_T, g.CLAMP_TO_EDGE]]) g.texParameteri(g.TEXTURE_2D, k, v); return t; };
  const calque = tex(g.LINEAR), bandes = tex(g.LINEAR), octets = new Uint8Array(24), vide = g.createVertexArray(), vao = g.createVertexArray(), vb = g.createBuffer(); g.bindVertexArray(vao); g.bindBuffer(g.ARRAY_BUFFER, vb); g.bufferData(g.ARRAY_BUFFER, NB * PAS * 4, g.DYNAMIC_DRAW); g.enableVertexAttribArray(0); g.vertexAttribPointer(0, 4, g.FLOAT, false, PAS * 4, 0); g.enableVertexAttribArray(1); g.vertexAttribPointer(1, 4, g.FLOAT, false, PAS * 4, 16); g.bindVertexArray(null);
  let T: Record<string, Toile> = {}, w = 0, h = 0, sens = 0, mort = false; const jette = () => { for (const x of Object.values(T)) { g.deleteTexture(x.t); g.deleteFramebuffer(x.f); } T = {}; };
  const hdr = !!g.getExtension('EXT_color_buffer_float') || !!g.getExtension('EXT_color_buffer_half_float'); const toile = (x: number, y: number): Toile => { x = max(2, floor(x)); y = max(2, floor(y)); const t = tex(g.LINEAR); g.texImage2D(g.TEXTURE_2D, 0, hdr ? g.RGBA16F : g.RGBA8, x, y, 0, g.RGBA, hdr ? g.HALF_FLOAT : g.UNSIGNED_BYTE, null); const f = g.createFramebuffer()!; g.bindFramebuffer(g.FRAMEBUFFER, f); g.framebufferTexture2D(g.FRAMEBUFFER, g.COLOR_ATTACHMENT0, g.TEXTURE_2D, t, 0); g.clearColor(0, 0, 0, 1); g.clear(g.COLOR_BUFFER_BIT); return { t, f, w: x, h: y }; };
  const lie = (n: number, t: WebGLTexture) => { g.activeTexture(g.TEXTURE0 + n); g.bindTexture(g.TEXTURE_2D, t); }, cible = (t: Toile | null) => { g.bindFramebuffer(g.FRAMEBUFFER, t?.f ?? null); g.viewport(0, 0, t?.w ?? w, t?.h ?? h); }, plan = () => { g.bindVertexArray(vide); g.drawArrays(g.TRIANGLES, 0, 3); };
  const surPerte = (x: Event) => { x.preventDefault(); if (!mort) { mort = true; perdu(); } }; e.addEventListener('webglcontextlost', surPerte);
  return {
    taille(a, b) { w = a; h = b; jette(); T = { e: toile(w, h), p0: toile(w / 2, h / 2), p1: toile(w / 2, h / 2) }; for (const k of [1, 2, 3]) { T['a' + k] = toile(w / (1 << k), h / (1 << k)); T['b' + k] = toile(w / (1 << k), h / (1 << k)); } },
    rend(v) {
      if (mort || !w) return; const m = v.h, bo = [v.boite[0] / w, v.boite[1] / h, v.boite[2] / w, v.boite[3] / h] as const; g.disable(g.BLEND); g.pixelStorei(g.UNPACK_PREMULTIPLY_ALPHA_WEBGL, true); lie(0, calque); g.texImage2D(g.TEXTURE_2D, 0, g.RGBA, g.RGBA, g.UNSIGNED_BYTE, v.atl); g.pixelStorei(g.UNPACK_PREMULTIPLY_ALPHA_WEBGL, false); g.pixelStorei(g.UNPACK_ALIGNMENT, 1); for (let i = 0; i < 24; i++) octets[i] = m.ba[i] * 255; lie(1, bandes); g.texImage2D(g.TEXTURE_2D, 0, g.R8, 24, 1, 0, g.RED, g.UNSIGNED_BYTE, octets);
      const eteint = (1 - m.som) * (1 - m.abV * .85); g.useProgram(L.p); g.uniform1i(L.u('L'), 0); g.uniform1i(L.u('S'), 1); g.uniform4f(L.u('boite'), ...bo); g.uniform2f(L.u('R'), w, h); g.uniform3f(L.u('C'), v.c[0], v.c[1], v.c[2]); g.uniform4f(L.u('m'), m.niv * eteint, m.grave, m.coup, m.t); cible(T.e); plan();
      if (v.n) { g.enable(g.BLEND); g.blendFunc(g.ONE, g.ONE); g.useProgram(Q.p); g.uniform2f(Q.u('R'), w, h); g.bindVertexArray(vao); g.bindBuffer(g.ARRAY_BUFFER, vb); g.bufferSubData(g.ARRAY_BUFFER, 0, v.pts, 0, v.n * PAS); g.drawArrays(g.POINTS, 0, v.n); g.disable(g.BLEND); }
      let avant = T.p0; if (niveau > 1) { const a = sens ? T.p0 : T.p1, b = sens ? T.p1 : T.p0; sens ^= 1; g.useProgram(R.p); lie(0, T.e.t); lie(2, a.t); g.uniform1i(R.u('E'), 0); g.uniform1i(R.u('P'), 2); g.uniform2f(R.u('c'), v.c[0] / w, v.c[1] / h); g.uniform2f(R.u('R'), w, h); g.uniform3f(R.u('m'), m.niv * eteint, m.coup, m.t); cible(b); plan(); avant = b; }
      g.useProgram(B.p); g.uniform1i(B.u('E'), 0); let src = T.e; for (const k of [1, 2, 3]) { const a = T['a' + k], b = T['b' + k]; lie(0, src.t); g.uniform2f(B.u('d'), 1 / a.w, 0); cible(a); plan(); lie(0, a.t); g.uniform2f(B.u('d'), 0, 1 / a.h); cible(b); plan(); src = b; }
      g.useProgram(C.p); [calque, bandes, T.e.t, T.b1.t, T.b2.t, T.b3.t, avant.t].forEach((t, i) => lie(i, t)); 'L S E B1 B2 B3 P'.split(' ').forEach((n, i) => g.uniform1i(C.u(n), i)); g.uniform4f(C.u('boite'), ...bo); g.uniform2f(C.u('R'), w, h); g.uniform3f(C.u('C'), v.c[0], v.c[1], v.c[2]); g.uniform4f(C.u('m'), m.niv * eteint, m.grave, m.coup, m.t); g.uniform4f(C.u('n'), m.gl, m.abV, m.rouge, m.temps); const o = new Float32Array(8); v.ondes.forEach((x, i) => { o[i * 2] = x[0]; o[i * 2 + 1] = x[1]; }); g.uniform2fv(C.u('ondes[0]'), o); cible(null); plan();
    },
    fin() { mort = true; e.removeEventListener('webglcontextlost', surPerte); rends(); },
  };
}

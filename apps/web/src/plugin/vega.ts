// Vega, le chat : la première mascotte, et le modèle de toutes les autres. Son dessin tient en deux calques, ce qui est plein et ce qui brille.
import { borne, CLAIR, CX, CY, cos, CYAN, deux, ecouteur, anneaux, eclairs, etoile, gueule, largeur, max, mele, NOIR, ronfle, ROSE, sin, TAU, VIF, VIOLET, type C2, type H } from './trait.ts';

const chemins = {
  arceau: new Path2D('M60 116C54 -10 266 -10 260 116'), oeil: new Path2D('M88 122C100 106 130 110 146 140C138 157 118 160 104 152C94 146 88 136 88 122Z'), sourcil: new Path2D('M84 112C98 98 126 100 148 126'), content: new Path2D('M91 146C98 120 132 120 143 146'), dort: new Path2D('M89 134C100 150 130 154 145 142'),
  moustaches: new Path2D('M94 174L50 184M100 183L62 200'), nez: new Path2D('M153 160H167L160 168Z'), levre: new Path2D('M138 172C146 181 156 180 160 171C164 180 174 181 182 172'), poils: new Path2D('M84 170L74 175M90 178L84 188M80 104L78 116M84 98L83 108M118 194L113 188M132 199L128 192M148 74L151 82M140 73L144 80'),
};

/** Contour d'une moitié de tête, du front au menton. Les oreilles, les joues et la mâchoire bougent. */
function contour(c: C2, h: H, d: 0 | 1) { const o = h.ore[d], ox = -h.som * 16 + o * 5, oy = h.som * 13 - o * 6 - h.niv * 2, j = h.k * 3 + h.coup * 5, m = h.k * 7;
  c.beginPath(); c.moveTo(160, 68); c.bezierCurveTo(148, 67, 138, 68, 130, 71); c.lineTo(91 + ox, 25 + oy); c.bezierCurveTo(86 + ox, 20 + oy, 79 + ox, 22 + oy, 78 + ox, 29 + oy); c.lineTo(72, 94); c.bezierCurveTo(67, 108, 66, 126, 69, 142); c.bezierCurveTo(71, 153, 74, 160, 79, 166); c.lineTo(62 - j, 177); c.lineTo(86, 179); c.lineTo(81 - j * .7, 194 + j * .4); c.lineTo(104, 191 + m * .4); c.bezierCurveTo(120, 201 + m * .8, 140, 206 + m, 160, 206 + m); return [ox, oy] as const; }
function interieur(c: C2, ox: number, oy: number) { const x = 90 + ox * .8, y = 45 + oy * .8; c.beginPath(); c.moveTo(116, 76); c.lineTo(x, y); c.lineTo(85, 88); c.bezierCurveTo(94, 81, 104, 77, 116, 76); c.closePath(); return [x, y] as const; }
const place = (c: C2, h: H) => { c.translate(CX + h.x, CY + h.y + 74); c.rotate(h.rot); const e = 1 + h.coup * .05, a = h.hoche * .03; c.scale(e + a * .7, e - a); c.translate(-CX, -CY - 74); };

/** Calque plein : pelage, casque, gueule. */
export function plein(c: C2, h: H) {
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
  deux(c, d => ecouteur(c, h, d));
  c.restore();
}
/** Du bleu pétrole au cyan ; au rose quand le son sature. */
const iris = (c: C2, h: H) => { const g = c.createLinearGradient(0, 106, 0, 158); g.addColorStop(0, mele('#0B4B66', '#5E0C33', h.rouge)); g.addColorStop(.55, mele('#1FA5C4', '#D12A76', h.rouge)); g.addColorStop(1, mele(CLAIR, '#FF7AB8', h.rouge)); return g; };
const RAIES = [[160, 78, 160, 104], [146, 79, 150, 98], [174, 79, 170, 98], [132, 82, 139, 95], [188, 82, 181, 95]] as const;

/** Calque qui brille : néons, yeux, rayures, anneaux du casque, éclairs. */
export function brille(c: C2, h: H) {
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
    c.globalAlpha = A; c.fillStyle = '#fff'; etoile(c, ex, ey, 15.5 * (.52 + h.vite * .5 + h.joie * .3 + h.coup * .3), h.t * .55); c.fill(); c.restore(); c.beginPath(); c.arc((d ? 192 : 106) + h.tx * 4, 126 + h.ty * 3, 5, 0, TAU); c.fillStyle = '#fff'; c.globalAlpha = A; c.fill(); c.restore(); }
  c.translate(px * .5, py * .5); if (h.k > .03) { c.save(); largeur(c, h); gueule(c, h); c.strokeStyle = VIF; c.globalAlpha = A * borne(h.k * 3) * .9; c.lineWidth = 2.4; c.stroke(); c.restore(); } c.globalAlpha = A * .35; c.fillStyle = ROSE; c.fill(chemins.nez); c.restore();
  deux(c, d => anneaux(c, h, d, A, veille));
  eclairs(c, h);
  c.restore();
  ronfle(c, h);
}

/** Points du dessin d'où partent les étincelles. */
export const SOURCES = [[78, 26], [242, 26], [58, 130], [262, 130], [66, 178], [254, 178], [84, 194], [236, 194], [130, 71], [190, 71], [160, 208], [110, 200], [210, 200]] as const;
/** Sa silhouette d'un seul trait, à l'épaisseur en cours. */
export function halo(c: C2, h: H) { c.save(); place(c, h); deux(c, d => { contour(c, h, d); c.stroke(); }); c.restore(); }

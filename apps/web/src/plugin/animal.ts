// Dessine une mascotte à partir de sa fiche (animaux.ts), avec le trait de Vega : même pelage sombre, mêmes néons en trois couleurs, même casque, mêmes yeux de verre à pupille en étoile.
// Une fiche décrit la moitié gauche dans un cadre de 320 × 226, l'axe est à x = 160. Le reste vient du miroir et des gestes.
import { abs, anneaux, astre, borne, CX, CY, cos, deux, eclairs, ecouteur, gueule, largeur, max, mele, min, NOIR, PI, ronfle, sin, TAU, type C2, type H, type Pose } from './trait.ts';

/** Un geste : sa durée en secondes, et ce qu'il fait à la pose quand `q` va de 0 à 1. */
export type Geste = { d: number; f: (p: Pose, q: number, h: H) => void };
export type Animal = {
  nom: string; /** « le chien », « the dog » */ art: [string, string]; /** Pour « Clique pour le faire réagir ». */ elle?: boolean; trait: [string, string];
  /** Néons, du haut vers le bas. */ neon: [string, string, string]; /** Pelage : lumière, milieu, ombre. */ poil: [string, string, string];
  cadre?: { x?: number; y?: number; s?: number };
  /** Du sommet du crâne au menton. */ tete: string; poils?: string; moust?: string;
  ore?: { d: string; dedans?: string; pli?: string; pivot: [number, number]; /** réponse aux coups */ amp?: number; /** chute quand elle dort */ mou?: number; /** passe devant la tête */ devant?: boolean; /** angle de départ : gauche, droite */ base?: [number, number]; coul?: [string, string]; pointe?: string };
  /** Taches et masques, du dessous vers le dessus. Une tache qui touche l'axe doit être opaque : les deux moitiés s'y recouvrent. `c` : 0 à gauche, 1 à droite, sinon les deux. */ zones?: { d: string; f: string; bord?: string; a?: number; c?: 0 | 1 }[];
  /** Cinq traits du front : l'indicateur de niveau. Un trait nul fait un point. */ raies: readonly (readonly [number, number, number, number])[]; gros?: number;
  oeil: { x: number; y: number; rx: number; ry: number; d?: string; iris: [string, string, string]; /** pupille : taille, branches, creux, étirement */ r: number; n?: number; creux?: number; sx?: number; sy?: number; /** paupière au repos, 0 à 1, et sa pente */ pau?: number; pente?: number; sourcil?: string | null; cerne?: string; joie?: string; dort?: string; reg?: number };
  nez?: { d: string; sombre?: boolean; c?: string }; bouche?: { y: number; l?: number; /** hauteur, si la bouche n'a pas les proportions de Vega */ v?: number; forme?: 'w' | 'u'; dents?: 'crocs' | 'incisives' | 'une'; levre?: string };
  casque?: { x?: number; y?: number; r?: number; arc?: string };
  /** Ce qui passe derrière tout, puis devant le visage. `n` : calque, 0 plein, 1 lumineux. */ dos?: (c: C2, h: H, n: 0 | 1, A: number) => void; face?: (c: C2, h: H, n: 0 | 1, A: number) => void;
  /** Tempérament : 1 partout donne l'allure de Vega. */ corps?: { hoche?: number; danse?: number; penche?: number; saut?: number; vif?: number; /** réglage en cours : plisse les yeux (défaut) ou les écarquille */ curieux?: boolean };
  /** Petits gestes de temps en temps. */ tics: Geste[]; /** Réaction au clic. */ tour: Geste; /** yeux ouverts pendant le tour */ ouverts?: boolean; /** le tour ne saute pas */ pose?: boolean;
};

// ── Chemins, construits une fois ──
const prep = new WeakMap<Animal, ReturnType<typeof prepare>>();
const ARC = 'M60 116C54 -10 266 -10 260 116', LEVRE = { w: 'M138 172C146 181 156 180 160 171C164 180 174 181 182 172', u: 'M137 171C145 180 152 182 160 182C168 182 175 180 183 171' }, DENTS = { crocs: 'M143 177L148 188L153 178ZM167 178L172 188L177 177Z', incisives: 'M152.5 178.5H159.4V188.5Q156 191.5 152.5 188.5ZM160.6 178.5H167.5V188.5Q164 191.5 160.6 188.5Z', une: 'M167 178L172 187L177 177Z' };
function prepare(A: Animal) {
  const n = A.tete.match(/-?\d*\.?\d+/g)!, moitie = new Path2D(`${A.tete}L160.5 ${n[n.length - 1]}L160.5 ${n[1]}Z`); const o = A.oeil, { x, y, rx, ry } = o, P = (d?: string | null) => (d ? new Path2D(d) : null); let oeil: Path2D; if (o.d) oeil = new Path2D(o.d); else { oeil = new Path2D(); oeil.ellipse(x, y, rx, ry, 0, 0, TAU); }
  const w = rx * .92; return { moitie, trait: new Path2D(A.tete), ore: P(A.ore?.d), dedans: P(A.ore?.dedans), pli: P(A.ore?.pli), pointe: P(A.ore?.pointe), zones: (A.zones ?? []).map(z => new Path2D(z.d)), poils: P(A.poils), moust: P(A.moust), oeil, nez: P(A.nez?.d), levre: new Path2D(A.bouche?.levre ?? LEVRE[A.bouche?.forme ?? 'w']), dents: P(A.bouche?.dents && DENTS[A.bouche.dents]), arc: new Path2D(A.casque?.arc ?? ARC),
    sourcil: o.sourcil === null ? null : new Path2D(o.sourcil ?? `M${x - rx * .95} ${y - ry * .95}C${x - rx * .5} ${y - ry * 1.42} ${x + rx * .4} ${y - ry * 1.42} ${x + rx * .95} ${y - ry * .8}`), joie: new Path2D(o.joie ?? `M${x - w} ${y + ry * .32}C${x - w * .6} ${y - ry * .66} ${x + w * .6} ${y - ry * .66} ${x + w} ${y + ry * .32}`), dort: new Path2D(o.dort ?? `M${x - w} ${y}C${x - w * .5} ${y + ry * .62} ${x + w * .5} ${y + ry * .62} ${x + w} ${y}`) };
}
const pour = (A: Animal) => { let X = prep.get(A); if (!X) prep.set(A, X = prepare(A)); return X; };

// ── Pose ──
function place(c: C2, h: H, A: Animal) { const p = h.p, { x = 0, y = 0, s = 1 } = A.cadre ?? {}, e = 1 + h.coup * .05, a = h.hoche * .03, r = h.resp * .007; c.translate(CX + h.x + p.x + x, CY + h.y + 74 + p.y + y); c.rotate(h.rot + p.rot); c.scale((e + a * .7 - r * .4 + p.sx) * s, (e - a + r + p.sy) * s); c.translate(-CX, -CY - 74); if (p.tourne) { c.translate(160, 132); c.rotate(p.tourne); c.translate(-160, -132); } }
/** La mâchoire descend avec la voix, les joues se gonflent. */
const machoire = (c: C2, h: H) => { c.translate(160, 116); c.scale(1 + h.p.joue * .16, 1 + h.k * .05); c.translate(-160, -116); };
/** Place l'oreille : droite sur un coup, tombante quand elle dort. */
const oreille = (c: C2, h: H, A: Animal, d: 0 | 1) => { const o = A.ore!, [x, y] = o.pivot; c.translate(x, y); c.rotate((o.base?.[d] ?? 0) - h.som * (o.mou ?? .4) + h.ore[d] * (o.amp ?? .07) + h.p.ore[d] - h.conc * .05); c.translate(-x, -y); };
/** Paupière : au repos, puis plus basse quand elle se concentre ou s'endort, plus haute quand elle s'étonne. */
const paupiere = (h: H, A: Animal) => { const o = A.oeil, r = o.pau ?? 0; return borne(r + (A.corps?.curieux ? -.12 : .26 - r * .3) * h.conc - h.surp * (r + .1) - h.vite * r * .35, 0, .8); };
const ouverture = (h: H, A: Animal, d: 0 | 1) => max(.03, h.oeil * h.p.o[d] * (1 + h.surp * .13 + (A.corps?.curieux ? h.conc * .07 : 0)) * (1 + h.k * .05));
const clos = (h: H, d: 0 | 1) => h.som >= .6 || h.joie >= .35 || h.p.o[d] < .2;
/** Se place dans l'œil : à gauche tel quel, à droite en miroir. */
const dansOeil = (c: C2, h: H, A: Animal, d: 0 | 1) => { const { x, y } = A.oeil; c.translate(d ? 320 - x : x, y); c.scale(d ? -1 : 1, ouverture(h, A, d)); c.translate(-x, -y); };
function sousPaupiere(c: C2, A: Animal, v: number) { const { x, y, rx, ry, pente = 0 } = A.oeil, Y = y - ry + v * 2 * ry; c.beginPath(); c.moveTo(x - rx - 9, Y - pente); c.lineTo(x + rx + 9, Y + pente); }
const iris = (c: C2, h: H, A: Animal) => { const { y, ry, iris: [a, b, e] } = A.oeil, g = c.createLinearGradient(0, y - ry, 0, y + ry); g.addColorStop(0, mele(a, '#5E0C33', h.rouge)); g.addColorStop(.55, mele(b, '#D12A76', h.rouge)); g.addColorStop(1, mele(e, '#FF7AB8', h.rouge)); return g; };
/** Se place sur la bouche : les formes sont celles de Vega, à la taille de l'animal. */
const surBouche = (c: C2, b: NonNullable<Animal['bouche']>) => { const l = b.l ?? 1; c.translate(160, b.y); c.scale(l, b.v ?? l); c.translate(-160, -173); };

/** Calque plein : pelage, casque, gueule. */
export function plein(c: C2, h: H, A: Animal) {
  const X = pour(A), px = h.tx * 8, py = h.ty * 5, [clair, moyen, noir] = A.poil, K = A.casque ?? {}; c.save(); place(c, h, A); c.lineJoin = c.lineCap = 'round'; A.dos?.(c, h, 0, 1);
  c.save(); c.translate(-h.tx * 3, 0); c.strokeStyle = NOIR; c.lineWidth = 16; c.stroke(X.arc); c.strokeStyle = '#2A2150'; c.lineWidth = 6; c.stroke(X.arc); c.restore();
  const poil = c.createRadialGradient(150, 56, 10, 160, 120, 130); poil.addColorStop(0, clair); poil.addColorStop(.45, moyen); poil.addColorStop(1, noir);
  const ores = () => A.ore && deux(c, d => { c.save(); oreille(c, h, A, d); c.fillStyle = poil; c.fill(X.ore!); if (X.dedans) { const [a, b] = A.ore!.coul ?? [mele(A.neon[0], '#2A1038', .35), mele(A.neon[1], '#1A0C2C', .72)], y = A.ore!.pivot[1], g = c.createLinearGradient(0, y - 56, 0, y); g.addColorStop(0, a); g.addColorStop(1, b); c.fillStyle = g; c.fill(X.dedans); } if (X.pointe) { c.save(); c.clip(X.ore!); c.fillStyle = '#07050E'; c.fill(X.pointe); c.restore(); } if (X.pli) { c.strokeStyle = noir; c.lineWidth = 4; c.stroke(X.pli); } c.restore(); });
  if (!A.ore?.devant) ores();
  c.save(); machoire(c, h); c.fillStyle = poil; deux(c, () => c.fill(X.moitie)); if (X.zones.length) deux(c, d => { c.save(); c.clip(X.moitie); X.zones.forEach((z, i) => { const k = A.zones![i]; if (k.c !== undefined && k.c !== d) return; c.fillStyle = k.f; c.globalAlpha = k.a ?? 1; c.fill(z); }); c.restore(); }); if (X.poils) { c.strokeStyle = mele(clair, '#7A68C8', .28); c.lineWidth = 2; deux(c, () => c.stroke(X.poils!)); } c.restore();
  if (A.ore?.devant) ores();
  c.save(); c.translate(px, py); c.strokeStyle = mele(clair, '#7A68C8', .22); c.lineWidth = A.gros ?? 5.5; c.beginPath(); for (const [a, b, x, y] of A.raies) { c.moveTo(a, b); c.lineTo(x, y + .01); } c.stroke();
  for (const d of [0, 1] as const) { if (clos(h, d)) { /* un fond sombre : l'œil fermé se lit aussi sur un visage clair */ c.save(); if (d) c.transform(-1, 0, 0, 1, 320, 0); c.strokeStyle = '#0B0A1C'; c.globalAlpha = .8; c.lineWidth = 6 * min(1, A.oeil.rx / 24 + .15) + 5; c.stroke(h.som >= .6 ? X.dort : X.joie); c.restore(); continue; } c.save(); dansOeil(c, h, A, d); c.strokeStyle = '#05030B'; c.lineWidth = 5; c.stroke(X.oeil); c.fillStyle = '#041720'; c.fill(X.oeil); c.globalAlpha = borne((h.ne - .45) * 3) * (1 - h.abV * .6); c.fillStyle = iris(c, h, A); c.fill(X.oeil); const v = paupiere(h, A); if (v > .02) { c.globalAlpha = 1; c.clip(X.oeil); sousPaupiere(c, A, v); c.lineTo(A.oeil.x + 60, 0); c.lineTo(A.oeil.x - 60, 0); c.closePath(); c.fillStyle = mele(clair, moyen, .3); c.fill(); } c.restore(); }
  c.translate(px * .5, py * .5);
  const b = A.bouche; if (b) { c.save(); surBouche(c, b); const u = b.forme === 'u';
    if (h.k > .03) { c.save(); largeur(c, h); if (u) machoirU(c, h); else gueule(c, h); c.clip(); c.fillStyle = '#26041A'; c.fillRect(110, 160, 100, 70); c.fillStyle = '#D93A86'; c.beginPath(); c.ellipse(160, 182 + h.k * 25, 15, 4 + h.k * 9, 0, 0, TAU); c.fill(); c.fillStyle = '#F58BBD'; c.beginPath(); c.ellipse(156, 180 + h.k * 23, 5, 1 + h.k * 2.4, 0, 0, TAU); c.fill(); c.restore(); }
    if (h.p.langue > .02) { const L = h.p.langue; c.save(); c.translate(160, 176); c.scale(1, L); c.fillStyle = '#E0457F'; c.beginPath(); c.moveTo(-9, 0); c.bezierCurveTo(-11, 14, -8, 26, 0, 26); c.bezierCurveTo(8, 26, 11, 14, 9, 0); c.closePath(); c.fill(); c.strokeStyle = '#8E1F52'; c.lineWidth = 1.6; c.beginPath(); c.moveTo(0, 3); c.lineTo(0, 17); c.stroke(); c.restore(); }
    if (X.dents) { c.fillStyle = '#fff'; c.save(); c.translate(0, 177); c.scale(1, 1 + h.k * .28); c.translate(0, -177); c.fill(X.dents); if (b.dents === 'incisives') { c.strokeStyle = '#B9AEE6'; c.lineWidth = .9; c.stroke(X.dents); } c.restore(); }
    c.strokeStyle = '#C9BFFF'; c.lineWidth = 3 / (b.l ?? 1); c.stroke(X.levre); c.restore(); }
  if (X.nez) { const z = A.nez!; if (z.sombre) { c.fillStyle = '#0A0614'; c.fill(X.nez); c.save(); c.clip(X.nez); c.fillStyle = '#FFFFFF30'; const [, a, q] = z.d.match(/M(-?[\d.]+) (-?[\d.]+)/)!; c.beginPath(); c.ellipse(154, +q - 3 + (+a > 150 ? 6 : 0), 7, 3.2, -.2, 0, TAU); c.fill(); c.restore(); } else { c.fillStyle = c.strokeStyle = z.c ?? '#F06DB6'; c.lineWidth = 3; c.fill(X.nez); c.stroke(X.nez); } }
  A.face?.(c, h, 0, 1); c.restore();
  deux(c, d => ecouteur(c, h, d, K.x, K.y, K.r)); c.restore();
}
/** Une gueule sans lèvre fendue : celle d'une grenouille, d'un ours ou d'un panda. */
function machoirU(c: C2, h: H) { const b = 3 + h.k * 22; c.beginPath(); c.moveTo(138, 172); c.bezierCurveTo(146, 180, 152, 182, 160, 182); c.bezierCurveTo(168, 182, 174, 180, 182, 172); c.bezierCurveTo(184, 176 + b * .8, 172, 179 + b, 160, 179 + b); c.bezierCurveTo(148, 179 + b, 136, 176 + b * .8, 138, 172); c.closePath(); }

/** Calque qui brille : néons, yeux, niveau, anneaux du casque, éclairs. */
export function brille(c: C2, h: H, A: Animal) {
  const X = pour(A), n = h.niv, [N0, N1, N2] = A.neon, eteint = (1 - h.som * .62) * (1 - h.abV * .72), nait = borne(h.ne / .7), vacille = h.ne < .9 ? (sin(h.ne * 61) * sin(h.ne * 37) > -.25 ? 1 : .25) : 1, E = eteint * vacille, veille = h.som * .12 * sin(h.t * 1.3), K = A.casque ?? {}, px = h.tx * 8, py = h.ty * 5; c.save(); place(c, h, A); c.lineJoin = c.lineCap = 'round';
  const neon = c.createLinearGradient(0, 20, 0, 210), gl = .5 + .1 * sin(h.t * .9); neon.addColorStop(0, N0); neon.addColorStop(gl - .06, N1); neon.addColorStop(1, N2); A.dos?.(c, h, 1, E);
  const gomme = (f: () => void) => { c.save(); c.globalAlpha = 1; c.globalCompositeOperation = 'destination-out'; f(); c.restore(); }, tete = () => { c.save(); machoire(c, h); deux(c, () => c.fill(X.moitie)); c.restore(); }, ores = () => { if (A.ore) deux(c, d => { c.save(); oreille(c, h, A, d); c.fill(X.ore!); c.restore(); }); }, contour = E * .92 + veille, gras = 3.5 + n * .9 + h.coup * 1.5;
  /** Un trait de néon, puis le reflet blanc qui le parcourt. */ const tube = (p: Path2D, l = gras) => { c.strokeStyle = neon; c.globalAlpha = contour; c.lineWidth = l; if (nait < 1) c.setLineDash([470 * nait, 500]); c.stroke(p); if (nait >= 1 && h.som < .5) { c.setLineDash([26, 210]); c.lineDashOffset = -h.t * (60 + n * 60); c.strokeStyle = '#fff'; c.globalAlpha = E * (.25 + n * .7); c.lineWidth = 2; c.stroke(p); } c.setLineDash([]); };
  c.save(); c.translate(-h.tx * 3, 0); gomme(() => { c.lineWidth = 14; c.stroke(X.arc); }); c.globalAlpha = E * (.7 + n * .3) + veille; c.strokeStyle = neon; c.lineWidth = 3; c.stroke(X.arc); c.setLineDash([22, 420]); c.lineDashOffset = -h.t * 190; c.strokeStyle = '#fff'; c.globalAlpha = E * n * .9; c.lineWidth = 2.4; c.stroke(X.arc); c.restore();
  const traitOre = () => deux(c, d => { c.save(); oreille(c, h, A, d); if (X.dedans) { c.fillStyle = N0; c.globalAlpha = E * (.12 + n * .3); c.fill(X.dedans); } tube(X.ore!, gras * .92); if (X.pli) { c.strokeStyle = N1; c.globalAlpha = E * .45; c.lineWidth = 2; c.stroke(X.pli); } c.restore(); });
  if (A.ore && !A.ore.devant) { gomme(ores); traitOre(); } gomme(tete);
  c.save(); machoire(c, h); if (X.zones.length) deux(c, d => { c.save(); c.clip(X.moitie); X.zones.forEach((z, i) => { const k = A.zones![i]; if (!k.bord || (k.c !== undefined && k.c !== d)) return; c.strokeStyle = k.bord; c.globalAlpha = E * (.3 + n * .22); c.lineWidth = 2; c.stroke(z); }); c.restore(); }); deux(c, () => tube(X.trait)); c.restore();
  if (A.ore?.devant) { gomme(ores); traitOre(); }
  c.save(); c.translate(px, py); const O = A.oeil;
  A.raies.forEach(([a, b, x, y], i) => { const v = borne(h.vite * 3.4 - (i ? i < 3 ? .7 : 1.4 : 0) + h.coup) * E; if (v <= .01) return; c.globalAlpha = v; c.strokeStyle = i ? i < 3 ? N1 : N0 : O.iris[2]; c.lineWidth = A.gros ?? 5.5; c.beginPath(); c.moveTo(a, b); c.lineTo(x, y + .01); c.stroke(); c.strokeStyle = '#fff'; c.globalAlpha = v * .7; c.lineWidth = (A.gros ?? 5.5) * .36; c.stroke(); });
  deux(c, d => { c.save(); if (X.sourcil) { c.globalAlpha = E * .6; c.strokeStyle = N1; c.lineWidth = 3; c.save(); c.translate(O.x, O.y - O.ry - h.k * 4 - h.joie * 5 - h.surp * 6 + (A.corps?.curieux ? -3 : 4) * h.conc); c.rotate(h.rouge * .16 + (A.corps?.curieux ? 0 : h.conc * .1)); c.translate(-O.x, -O.y + O.ry); c.stroke(X.sourcil); c.restore(); } if (X.moust) { c.globalAlpha = E * .6; c.strokeStyle = O.iris[2]; c.lineWidth = 2; c.save(); c.translate(97, 179); c.rotate(sin(h.t * 9 + d) * n * .07 - h.k * .05 + h.p.z * .04); c.translate(-97, -179); c.stroke(X.moust); c.restore(); } c.restore(); });
  // les yeux
  for (const d of [0, 1] as const) { if (clos(h, d)) { c.save(); if (d) c.transform(-1, 0, 0, 1, 320, 0); const dort = h.som >= .6; c.globalAlpha = dort ? .5 + .15 * sin(h.t * 1.3) : E; c.strokeStyle = O.iris[2]; c.lineWidth = 6 * min(1, O.rx / 24 + .15); c.stroke(dort ? X.dort : X.joie); c.restore(); continue; }
    c.save(); dansOeil(c, h, A, d); const v = paupiere(h, A), q = O.rx / 28; if (O.cerne) { c.strokeStyle = O.cerne; c.globalAlpha = E * .55; c.lineWidth = 2; c.stroke(X.oeil); } c.clip(X.oeil); if (v > .02) { sousPaupiere(c, A, v); c.lineTo(O.x + 60, O.y + 80); c.lineTo(O.x - 60, O.y + 80); c.closePath(); c.save(); c.clip(); } else c.save(); c.globalAlpha = E * borne((h.ne - .45) * 3) * (.1 + n * .16); c.fillStyle = iris(c, h, A); c.fill(X.oeil);
    c.translate(O.x, O.y); if (d) c.scale(-1, 1); const g = O.reg ?? 9 * q, ex = (h.tx + h.p.gx) * g + (d ? -1 : 1) * q, ey = (h.ty + h.p.gy) * g * .66 - q * 1.5; c.strokeStyle = '#fff'; c.lineWidth = .9; c.globalAlpha = E * .16; c.beginPath(); for (let i = 0; i < 20; i++) { const a = i * TAU / 20 + h.t * .15; c.moveTo(ex + cos(a) * 9 * q, ey + sin(a) * 9 * q); c.lineTo(ex + cos(a) * 20 * q, ey + sin(a) * 17 * q); } c.stroke();
    c.save(); c.translate(ex, ey); c.scale(O.sx ?? 1, O.sy ?? 1); c.globalAlpha = E; c.fillStyle = '#fff'; astre(c, 0, 0, O.r * (.62 + h.vite * .42 + h.joie * .3 + h.coup * .3) * (1 - h.surp * .32 + h.conc * .1), O.sx || O.sy ? sin(h.t * .9) * .08 : h.t * .55, O.n ?? 4, O.creux ?? .34); c.fill(); c.restore(); c.beginPath(); c.arc((-11 + h.tx * 4) * q, (-12 + h.ty * 3) * q + v * O.ry * .9, 5 * q, 0, TAU); c.fillStyle = '#fff'; c.globalAlpha = E; c.fill(); c.restore();
    if (v > .02) { sousPaupiere(c, A, v); c.strokeStyle = N1; c.globalAlpha = E * .85; c.lineWidth = 3.4; c.stroke(); } c.restore(); }
  c.translate(px * .5, py * .5); const b = A.bouche; if (b && h.k > .03) { c.save(); surBouche(c, b); largeur(c, h); if (b.forme === 'u') machoirU(c, h); else gueule(c, h); c.strokeStyle = mele(N0, '#FF4FA8', .5); c.globalAlpha = E * borne(h.k * 3) * .9; c.lineWidth = 2.4 / (b.l ?? 1); c.stroke(); c.restore(); }
  if (X.nez) { if (A.nez!.sombre) { c.globalAlpha = E * .8; c.strokeStyle = N1; c.lineWidth = 2.2; c.stroke(X.nez); } else { c.globalAlpha = E * .35; c.fillStyle = A.nez!.c ?? N0; c.fill(X.nez); } }
  A.face?.(c, h, 1, E); c.restore();
  deux(c, d => anneaux(c, h, d, E, veille, K.x, K.y, K.r, A.neon)); eclairs(c, h, K.x, K.y, A.ore ? A.ore.pivot[0] - 14 : 96, A.ore ? A.ore.pivot[1] - 40 : 40, A.neon); c.restore(); ronfle(c, h, N1);
}
/** Sa silhouette d'un seul trait, à l'épaisseur en cours. */
export function halo(c: C2, h: H, A: Animal) { const X = pour(A); c.save(); place(c, h, A); if (X.ore) deux(c, d => { c.save(); oreille(c, h, A, d); c.stroke(X.ore!); c.restore(); }); machoire(c, h); deux(c, () => c.stroke(X.trait)); c.restore(); }
/** Vers le repos en douceur : 0 au début et à la fin du geste, 1 au milieu. */
export const bosse = (q: number) => sin(borne(q) * PI), /** monte vite, tient, redescend */ tenue = (q: number, a = .2, b = .75) => q < a ? sin(q / a * PI / 2) : q < b ? 1 : cos((q - b) / (1 - b) * PI / 2), /** `n` allers-retours qui s'éteignent */ secoue = (q: number, n: number) => sin(q * n * TAU) * (1 - abs(q * 2 - 1));

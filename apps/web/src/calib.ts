// Déroulé de la calibration : écoute le micro, attend chaque « S » puis chaque « CH », garde les bonnes prises et redemande les autres. Rien à cliquer entre deux prises.
// Le son arrive par morceaux (`met`), d'où qu'il vienne : micro de l'application, ou piste de FL Studio dans le plugin. Il n'est gardé que le temps de le mesurer.
import { courbe, mesure, puissance, Suivi, type Mesure, type Quoi, type Refus } from './sibil.ts';
export const FOIS = 5;
export type Ennui = Refus | 'pareil';
export type Vue = { phase: 'silence' | 'attend' | 'prend' | 'pause' | 'fini'; quoi: Quoi; /** prises retenues */ s: (Mesure | null)[]; ch: (Mesure | null)[]; /** la prise attendue, de 0 à 4 */ rang: number; ennui: Ennui | null; /** volume des aigus, de 0 à 1 */ niveau: number; /** spectre du moment, en dB */ sp: number[] | null; /** rien n'arrive du micro */ muet: boolean };
const db = (x: number) => 10 * Math.log10(Math.max(1e-12, x)), vides = () => Array<Mesure | null>(FOIS).fill(null);
export class Calib {
  v: Vue = { phase: 'silence', quoi: 's', s: vides(), ch: vides(), rang: 0, ennui: null, niveau: 0, sp: null, muet: false };
  private suivi: Suivi; private son: Float32Array[] = []; private n = 0; /** tranche où commence le premier morceau gardé */ private t0 = 0; private bruit = 1e-9; private fond: number[] = []; private debut = -1; private calme = 0; private attente = 0; private pareils = 0; private rien = 0; private fin = 0; private reste = new Float32Array(0);
  constructor(readonly sr: number, private dit: (v: Vue) => void, private garde: { s?: (Mesure | null)[]; ch?: (Mesure | null)[] } = {}) { this.suivi = new Suivi(sr); if (garde.s) this.v = { ...this.v, s: garde.s }; if (garde.ch) this.v = { ...this.v, ch: garde.ch }; this.vise(); }
  /** Prochaine prise manquante : d'abord les S, puis les CH. */
  private vise() { const { s, ch } = this.v, i = s.indexOf(null), j = ch.indexOf(null); if (i >= 0) this.v = { ...this.v, quoi: 's', rang: i }; else if (j >= 0) this.v = { ...this.v, quoi: 'ch', rang: j }; else this.v = { ...this.v, phase: 'fini' }; }
  private change(x: Partial<Vue>) { this.v = { ...this.v, ...x }; this.dit(this.v); }
  /** Recommence une prise choisie ; les autres restent. */
  refais(quoi: Quoi, i: number) { const L = [...this.v[quoi]]; L[i] = null; this.v = { ...this.v, [quoi]: L, ennui: null, phase: 'pause' }; this.vise(); this.debut = -1; this.attente = 40; this.dit(this.v); }
  /** Du son vient d'arriver. */
  met(x: Float32Array) {
    if (this.v.phase === 'fini') return; const T = this.suivi.aigu, a = T.length; this.son.push(x); this.n += x.length; this.suivi.met(x);
    // un micro qui n'envoie que des zéros est coupé, ou n'est pas le bon
    let pic = 0; for (const v of x) pic = Math.max(pic, Math.abs(v)); this.rien = pic < 1e-5 ? this.rien + x.length : 0;
    for (let i = a; i < T.length; i++) this.tranche(i, T[i], this.suivi.grave[i]);
    /* on ne garde que trois secondes derrière soi */ while (this.n - this.son[0].length > this.sr * 3.2 && this.debut < 0) { this.n -= this.son[0].length; this.t0 += this.son[0].length; this.son.shift(); }
    const L = this.dernier(2048), niveau = Math.max(0, Math.min(1, (db(Math.max(...T.slice(-6), 1e-12)) + 66) / 54)); this.change({ niveau, sp: L ? courbe(puissance(L), this.sr) : null, muet: this.rien > this.sr * 1.5 });
  }
  private dernier(n: number) { if (this.reste.length !== n) this.reste = new Float32Array(n); let k = n; for (let i = this.son.length - 1; i >= 0 && k > 0; i--) { const c = this.son[i], m = Math.min(k, c.length); this.reste.set(c.subarray(c.length - m), k - m); k -= m; } return k > 0 ? null : this.reste; }
  private tranche(i: number, h: number, g: number) {
    if (this.v.phase === 'fini') return;
    if (this.attente > 0) { this.attente--; if (this.attente === 0) this.v = { ...this.v, phase: 'attend' }; return; }
    if (this.v.phase === 'silence') { /* le bruit de la pièce, d'abord */ this.fond.push(h); if (this.fond.length >= 50) { this.bruit = Math.max(1e-9, [...this.fond].sort((a, b) => a - b)[25]); this.v = { ...this.v, phase: 'attend' }; } return; }
    const seuil = Math.max(this.bruit * 10, 10 ** -6.1), fort = h > seuil || g > Math.max(10 ** -4.6, seuil * 8);
    if (this.debut < 0) { if (fort) { if (++this.calme >= 3) { this.debut = Math.max(0, i - 12); this.calme = 0; this.fin = 0; this.v = { ...this.v, phase: 'prend', ennui: null }; } } else { this.calme = 0; /* la pièce peut devenir plus bruyante */ this.bruit += (h - this.bruit) * 0.01; } return; }
    if (h > seuil || g > seuil * 8) this.calme = 0; else this.calme++; this.fin = i; if (this.calme >= 16 || i - this.debut > 280) this.juge();
  }
  private juge() {
    const p = this.suivi.pas, a = Math.max(0, this.debut * p - this.t0), b = (this.fin + 1) * p - this.t0, y = new Float32Array(Math.max(0, b - a)); let k = 0; for (const c of this.son) { const u = Math.max(a, k), v = Math.min(b, k + c.length); if (v > u) y.set(c.subarray(u - k, v - k), u - a); k += c.length; }
    this.debut = -1; this.calme = 0; let m: Mesure | Ennui = mesure(y, this.sr, this.bruit); const { quoi, rang } = this.v;
    /* un claquement ou un souffle bref n'est pas une prise ratée : on n'en parle pas */ if (m === 'court' && y.length < this.sr * 0.34) { this.v = { ...this.v, phase: 'attend' }; return; }
    /* au deuxième exercice, un « S » prononcé par habitude ; après deux fois, c'est la voix qui est faite comme ça */ if (typeof m !== 'string' && quoi === 'ch') { const S = this.v.s.filter((x): x is Mesure => !!x).map(x => x.f).sort((u, v) => u - v), r = S[S.length >> 1]; if (r && m.f > r * 0.93 && this.pareils < 2) { this.pareils++; m = 'pareil'; } }
    if (typeof m === 'string') { this.v = { ...this.v, phase: 'pause', ennui: m }; this.attente = 45; return; }
    const L = [...this.v[quoi]]; L[rang] = m; this.v = { ...this.v, [quoi]: L, ennui: null, phase: 'pause' }; this.vise(); this.attente = this.v.quoi !== quoi ? /* changement d'exercice : le temps de lire */ 170 : 35;
  }
}

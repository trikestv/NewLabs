// Les façades des effets : à quoi ressemble chaque famille, quel réglage passe devant, et la pochette dessinée à partir d'une chaîne.
// Dessin propre à NewLabs. Rien n'imite un appareil ni un logiciel précis.
import type { FxDef, Param } from '@newlabs/audio-engine'; import type { FxInst } from '@newlabs/project-format'; import { Slide, Val, type Skin } from '@newlabs/ui'; import { useT } from './store.ts'; import { fxDef } from '@newlabs/audio-engine'; import { catCol } from './icons.tsx';
export type Face = 'verre' | 'studio' | 'pedale' | 'espace';
/** Une façade dit le son : numérique et précis, métal d'un studio, pédale peinte, espace qui se propage. */
const FACES: Record<Face, [Skin, string[]]> = { verre: ['led', ['clean', 'eq', 'voice', 'pitch', 'util', 'rhythm']], studio: ['alu', ['comp', 'limit']], pedale: ['bak', ['dist', 'sat', 'amp']], espace: ['halo', ['delay', 'reverb', 'mod', 'neo', 'one']] };
export const faceOf = (cat: string) => (Object.keys(FACES) as Face[]).find(k => FACES[k][1].includes(cat)) ?? 'verre', skinOf = (cat: string) => FACES[faceOf(cat)][0];
/** Ce qu'on règle en premier : un, deux ou trois boutons plus gros que les autres. */
const DEVANT: Record<string, string> = {
  antifb: 'sens', deesser: 'red', gate: 'thr', denoise: 'red', tune: 'speed force', doubler: 'width', formant: 'form', robot: 'note', phone: 'drive', vocal: 'pres air', amp: 'drive', amp_pro: 'drive', cab: 'mic', cab_pro: 'blend', pitch: 'semi', octaver: 'o1',
  compander: 'thr', comp_digital: 'thr', comp_fb: 'thr', comp_opto: 'thr gain', comp_pedal: 'thr', transient: 'att sus', lim_clean: 'in', lim_fet: 'in', lim_vintage: 'in', pump: 'depth', gater: 'depth', eq3: 'low mid high', eq_simple: 'lc tilt air', multifilter: 'freq',
  delay_sync: 'fb', delay_filter: 'fb', delay_pp: 'fb', autofilter: 'freq', autopan: 'depth', autowah: 'depth', chorus: 'depth', ensemble: 'depth', widener: 'width', phaser: 'depth', phaser_deep: 'depth', flanger: 'depth', tremolo: 'depth', vibrato: 'depth',
  bitcrusher: 'bits', lofi: 'bits', dist_blues: 'drive', dist_tube: 'drive', fuzz_vintage: 'drive', fuzz_thick: 'drive', metal: 'drive', dist_classic: 'drive', exciter: 'amt', tape: 'drive', rev_room: 'decay', rev_vocal: 'decay', rev_shimmer: 'decay', rev_hybrid: 'decay', rev_spring: 'decay', rev_studio: 'decay', rev_conv: 'decay', gain: 'gain', reverse: 'fade', width: 'width', mono_st: 'width',
  effort: 'eff', stage: 'mel', chimera: 'gap', matter: 'grain', crowd: 'n', conso: 'sens', reply: 'wait', dejavu: 'mem', gravity: 'reb', trail: 'dur', orbits: 'sp', sympathy: 'dec'
};
/** Effets à voix ou à bandes : l'ordre met chaque voix dans sa colonne, le niveau sous la note, le gain sous le seuil. */
const ORDRE: Record<string, string> = { harmony: 'i1 l1 i2 l2 i3 l3 form width key scale', multipitch: 's1 l1 s2 l2 s3 l3 p1 p2 p3 dry', multiband: 'bands solo t1 g1 t2 g2 t3 g3 t4 g4 r1 r2 r3 r4 f1 f2 f3 att rel' };
/** Sépare ce qui passe devant du reste, dans l'ordre d'affichage. */
export function partage(d: FxDef): [Param[], Param[]] { const k = d.cat === 'one' ? ['amt'] : (DEVANT[d.id]?.split(' ') ?? []), o = ORDRE[d.id]?.split(' '), P = (x: string) => d.ps.find(p => p.k === x)!; return [k.map(P).filter(Boolean), o ? o.map(P) : d.ps.filter(p => !k.includes(p.k))]; }
export const tailleDevant = (d: FxDef, n: number) => (d.cat === 'one' ? 112 : n === 1 ? 92 : n === 2 ? 76 : 60);

/** Les effets d'une chaîne écrite, avec leur dosage : de quoi dessiner sa pochette. */
export const maillons = (chain: string) => chain.split(';').map(x => x.trim().split(':')[0]).filter(Boolean).map(x => { const [id, m] = x.split('@'); return { id, on: true, mix: m ? +m : fxDef(id)?.mix ?? 100 }; });
/** Pochette d'une chaîne : un anneau par effet, dans l'ordre du signal, de sa couleur ; plus le dosage est fort, plus l'anneau est large. Deux chaînes différentes ne se ressemblent pas. */
export function Pochette({ fx, s = 100 }: { fx: Pick<FxInst, 'id' | 'mix' | 'on'>[]; s?: number }) {
  const L = fx.filter(f => f.on !== false).map(f => ({ c: catCol(fxDef(f.id)?.cat ?? ''), w: 0.35 + 0.65 * Math.min(1, (f.mix ?? 100) / 100) })), n = Math.max(1, L.length), pas = 118 / (n + 1.2), h = fx.reduce((a, f) => [...f.id].reduce((x, c) => (x * 31 + c.charCodeAt(0)) >>> 0, a), 7), x = 72 + (h % 5) * 9, y = 78 + ((h >> 4) % 4) * 6;
  return <svg className="pch" viewBox="0 0 160 100" preserveAspectRatio="xMidYMid slice" width={s === 100 ? undefined : s} height={s === 100 ? undefined : s} aria-hidden><rect width="160" height="100" fill="#0C0B12" />{L.map((q, i) => <circle key={i} cx={x} cy={y} r={pas * (i + 1)} fill="none" stroke={q.c} strokeWidth={pas * 0.72 * q.w} strokeOpacity={0.92} />)}<circle cx={x} cy={y} r={pas * 0.3} fill={L[0]?.c ?? '#34343F'} /></svg>;
}
/** Le dosage de tout effet, au même endroit : à droite de la carte, du son d'origine (en bas) à l'effet seul (en haut). */
export function Dosage({ v, def, set }: { v: number; def: number; set: (v: number) => void }) { const t = useT(), s = { min: 0, max: 100, def, unit: '%' }, n = t('Dosage', 'Mix'); return <div className="mixc"><span className="kl">{n}</span><Slide s={s} v={v} set={set} label={n} /><Val s={s} v={v} set={set} label={n} /></div>; }

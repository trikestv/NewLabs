// Traduit un projet (immuable) en commandes pour le moteur, en n'envoyant que les différences.
import { clipLen, fadeExp, trackNotes, type Clip, type FxInst, type Project, type Track } from '@newlabs/project-format';
export type Param = { k: string; fr: string; en: string; min: number; max: number; def: number; unit: string; t: number };
export type FxDef = { id: string; cat: string; fr: string; en: string; mix: number; ps: Param[] };
export type InstCat = { patches: { id: string; fr: string; en: string; cat: string; bank: string; p: number[] }[]; params: Param[]; lab: Param[]; kits: { id: string; fr: string; en: string; bank: string }[]; pads: { fr: string; en: string }[] };
export type BankZone = { a: number; b: number; r?: number; k?: [number, number]; p?: number; v: [number, number]; rr?: number; g?: number; l?: [number, number]; rel?: number };
/** Banque prête dans un moteur : son numéro et ses zones, à plat. */
export type BankRef = { num: number; zones: number[] };
export type Send = (a: any[]) => void;
export const dbg = (d: number) => (d <= -59.5 ? 0 : Math.pow(10, d / 20));

/** Morceaux audio réels d'un clip : une prise composite donne plusieurs segments avec fondus courts. */
export function audioParts(c: Clip, bpm: number) {
  if (!c.takes?.length || !c.comp?.length) return c.sample ? [{ sample: c.sample, start: c.start, off: c.off, dur: c.dur, fin: c.fin, fout: c.fout, ein: fadeExp(c.cin), eout: fadeExp(c.cout) }] : [];
  const X = 0.012, k = bpm / 60;
  return c.comp.filter(s => s.to > c.off && s.from < c.off + c.dur).map(s => { const t = c.takes![s.take], a = Math.max(s.from, c.off), b = Math.min(s.to, c.off + c.dur), first = a <= c.off + 1e-6, last = b >= c.off + c.dur - 1e-6, x = first ? 0 : X / 2, y = last ? 0 : X / 2; return { sample: t.sample, start: c.start + (a - c.off - x) * k, off: Math.max(0, t.off + a - x), dur: Math.min(b - a + x + y, Math.max(0, t.dur - a + x)), fin: first ? c.fin : X, fout: last ? c.fout : X, ein: first ? fadeExp(c.cin) : 1, eout: last ? fadeExp(c.cout) : 1 }; });
}
export class Syncer {
  prev: Project | null = null;
  constructor(private send: Send, private defs: FxDef[], private inst: InstCat, private num: (id: string) => number, public dry = false, private bank: (name: string) => BankRef | null = () => null) {}
  bankOf(t: Track) { return t.synth ? this.inst.patches[t.synth.patch]?.bank ?? '' : t.drums ? this.inst.kits[t.drums.kit]?.bank ?? '' : ''; }
  private zones(t: Track) { const n = this.bankOf(t), b = n ? this.bank(n) : null; if (b) this.send(['@buf', b.zones, 'zones_set', t.id, b.num, b.zones.length / 12]); }
  /** Une banque vient d'arriver : les pistes qui l'attendaient passent du son de secours au vrai son. */
  arrived(name: string) { for (const t of this.prev?.tracks ?? []) if (this.bankOf(t) === name) this.zones(t); }
  fxIndex(id: string) { return this.defs.findIndex(d => d.id === id); }
  private fxParams(tid: number, i: number, f: FxInst, o?: FxInst) { const d = this.defs[this.fxIndex(f.id)]; d.ps.forEach((q, k) => { const v = f.p[q.k] ?? q.def; if (!o || (o.p[q.k] ?? q.def) !== v) this.send(['fx_param', tid, i, k, v]); }); if (!o || o.on !== f.on || o.mix !== f.mix || o.sc !== f.sc) this.send(['fx_state', tid, i, f.on ? 1 : 0, f.mix, f.sc]); }
  private chain(tid: number, a: FxInst[], b: FxInst[]) {
    b = b.filter(f => this.fxIndex(f.id) >= 0); a = a.filter(f => this.fxIndex(f.id) >= 0); const cur = [...a];
    for (let i = cur.length - 1; i >= 0; i--) if (!b.some(f => f.uid === cur[i].uid && f.id === cur[i].id)) { this.send(['fx_remove', tid, i]); cur.splice(i, 1); }
    b.forEach((f, i) => { const j = cur.findIndex(q => q.uid === f.uid); if (j < 0) { this.send(['fx_insert', tid, i, this.fxIndex(f.id)]); cur.splice(i, 0, f); this.fxParams(tid, i, f); } else { if (j !== i) { this.send(['fx_move', tid, j, i]); cur.splice(i, 0, cur.splice(j, 1)[0]); } if (cur[i] !== f) this.fxParams(tid, i, f, cur[i]); } });
  }
  mix(t: Track, mon: boolean) { this.send(['track_mix', t.id, dbg(t.vol), t.pan, t.mute ? 1 : 0, t.solo ? 1 : 0, mon ? 1 : 0, t.ab ? 1 : 0]); }
  apply(p: Project, monId = -1, prevMon = -1) {
    const o = this.prev, S = this.send; if (!o || o.bpm !== p.bpm) S(['set_bpm', p.bpm]); if (!o || o.sig !== p.sig) S(['set_sig', p.sig]); if (!this.dry && (!o || o.loop !== p.loop)) S(['set_loop', p.loop.on ? 1 : 0, p.loop.a, p.loop.b]);
    const ids = new Set(p.tracks.map(t => t.id)); o?.tracks.forEach(t => { if (!ids.has(t.id)) S(['track_del', t.id]); });
    for (const t of [...p.tracks, p.master]) {
      const q = t.id === 0 ? o?.master : o?.tracks.find(x => x.id === t.id); if (!q && t.id !== 0) S(['track_add', t.id, t.kind === 'bus' ? 1 : 0]);
      const bpmCh = !o || o.bpm !== p.bpm, mon = t.id === monId, monCh = mon !== (t.id === prevMon); if (q === t && !bpmCh && !monCh) continue;
      if (!q || q.synth?.patch !== t.synth?.patch || q.kind !== t.kind) if (t.synth) { S(['inst_set', t.id, 1, t.synth.patch]); this.zones(t); }
      if (t.synth && (!q || q.synth !== t.synth)) this.inst.patches[t.synth.patch]?.p.forEach((d, i) => { const v = t.synth!.p[i] ?? d; if (!q || q.synth?.patch !== t.synth!.patch || (q.synth?.p[i] ?? d) !== v) S(['inst_param', t.id, i, v]); });
      if (t.drums && (!q || q.drums?.kit !== t.drums.kit)) { S(['inst_set', t.id, 2, t.drums.kit]); this.zones(t); } if (t.drums && q?.drums !== t.drums) t.drums.pp.forEach((v, i) => { if (!q || q.drums?.kit !== t.drums!.kit || q.drums?.pp[i] !== v) S(['inst_param', t.id, i, v]); });
      if (t.drums) for (let i = 0; i < 12; i++) { const v = t.drums.own?.[i]?.id ?? null, w = q?.drums?.own?.[i]?.id ?? null; if (v !== w || (v && q?.drums?.kit !== t.drums.kit)) S(['drum_pad', t.id, i, v ? this.num(v) : 0]); }
      if (t.sampler && q?.sampler !== t.sampler) { if (!q) S(['inst_set', t.id, 3, 0]); t.sampler.p.forEach((v, i) => S(['inst_param', t.id, i, v])); if (!q || q.sampler?.sample !== t.sampler.sample || q.sampler?.slices !== t.sampler.slices) S(['@buf', t.sampler.slices.flat(), 'sampler_set', t.id, t.sampler.sample ? this.num(t.sampler.sample) : 0, t.sampler.slices.length]); }
      if (!q || q.fx !== t.fx) this.chain(t.id, q?.fx ?? [], t.fx);
      if (!q || q.sends !== t.sends) { S(['sends_clear', t.id]); t.sends.forEach(s => S(['send_add', t.id, s.bus, dbg(s.db)])); }
      if (!q || q.clips !== t.clips || q.arp !== t.arp || (bpmCh && t.clips.length)) { S(['clips_clear', t.id]); const notes: number[][] = []; for (const n of trackNotes(t)) notes.push([n.s, n.e, n.n, n.v + (t.drums && n.h ? 2 : 0)]); for (const c of t.clips) if (c.mute || c.kind === 'midi') continue; else for (const a of audioParts(c, p.bpm)) S(['clip_add', t.id, this.num(a.sample), a.start, a.off, a.dur, dbg(c.gain), a.fin, a.fout, c.rate, c.rev ? 1 : 0, a.ein, a.eout]);
        notes.sort((x, y) => x[0] - y[0]); S(['@buf', notes.flat(), 'notes_set', t.id, notes.length]); }
      if (!q || q.autos !== t.autos || q.fx !== t.fx) { S(['auto_clear', t.id]); for (const a of t.autos) { if (!a.on || !a.pts.length) continue; let slot = -1, k = a.p === 'pan' ? 1 : 0; if (a.fx) { slot = t.fx.filter(f => this.fxIndex(f.id) >= 0).findIndex(f => f.uid === a.fx); if (slot < 0) continue; const d = this.defs[this.fxIndex(t.fx.find(f => f.uid === a.fx)!.id)]; k = a.p === 'mix' ? 99 : d.ps.findIndex(x => x.k === a.p); if (k < 0) continue; } S(['@buf', a.pts.flatMap(q => [q.b, q.v]), 'auto_add', t.id, slot, k, a.pts.length]); } }
      if ((q?.frozen ?? null) !== (t.frozen ?? null)) S(['freeze', t.id, t.frozen ? this.num(t.frozen.sample) : -1, t.frozen?.start ?? 0, t.frozen?.dur ?? 0]);
      this.mix(t, mon);
    }
    this.prev = p;
  }
}
export const hasLen = (t: Track, bpm: number) => t.clips.some(c => clipLen(c, bpm) > 0);

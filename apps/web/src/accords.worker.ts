// Détection d'accords hors du fil principal. Un fil prépare le morceau et rassemble les avis ; tous écoutent des passages, chacun de son côté.
import { NLCore } from '../../../packages/audio-engine/src/core.js';
export type Tour = { i: number; k: number; x: Float32Array };
export type Dit = { t: 'pret' } | { t: 'tours'; T: Tour[] } | { t: 'avis'; i: number; y: Float32Array } | { t: 'lu'; res: any } | { t: 'err'; msg: string };
let core: any = null; const post = (m: Dit, tr: Transferable[] = []) => (self as any).postMessage(m, tr);
const pose = (b: Uint8Array) => { const p = core.x.ch_ptr(b.length); new Uint8Array(core.x.memory.buffer, p, b.length).set(b); }, octets = (x: Float32Array) => new Uint8Array(x.buffer, x.byteOffset, x.byteLength);
self.onmessage = ({ data: m }: MessageEvent) => { try { const x = core?.x;
  if (m.t === 'modele') { core = new NLCore(m.wasm, m.sr); pose(new Uint8Array(m.net)); if (!core.x.ch_load()) throw new Error('modele'); post({ t: 'pret' }); }
  else if (m.t === 'son') { // Une piste séparée n'a souvent pas de rythme net : ses temps viennent du morceau complet.
    let bt: Float32Array | null = null; if (m.mix) { core.cmd(['@smp', 2, m.sr, [m.mix]]); bt = core.floats(x.ch_tempo(2)); x.sample_free(2); }
    core.cmd(['@smp', 1, m.sr, [m.pcm]]); const n = x.ch_begin(1); x.sample_free(1); if (bt && bt.length > 6) { const b = bt.subarray(1); new Float64Array(x.memory.buffer, x.buf_ptr(b.length), b.length).set(b); x.ch_beats(b.length, bt[0]); }
    const T: Tour[] = Array.from({ length: n }, (_, i) => ({ i, k: x.ch_net(i), x: core.floats(x.ch_feat(i)) })); post({ t: 'tours', T }, T.map(q => q.x.buffer)); }
  else if (m.t === 'tour') { pose(octets(m.x)); const y = core.floats(x.ch_calc(m.k)); post({ t: 'avis', i: m.i, y }, [y.buffer]); }
  else if (m.t === 'pose') { pose(octets(m.y)); x.ch_put(m.i); }
  else if (m.t === 'lis') post({ t: 'lu', res: JSON.parse(new TextDecoder().decode(core.bytes(x.ch_read(m.lv, 1)))) });
} catch (e: any) { post({ t: 'err', msg: String(e?.message ?? e) }); } };

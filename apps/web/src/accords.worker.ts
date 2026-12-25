// Détection d'accords hors du fil principal : l'interface reste fluide pendant l'analyse.
import { NLCore } from '../../../packages/audio-engine/src/core.js';
let core: any = null; const post = (m: any) => (self as any).postMessage(m);
const read = (lv: number) => JSON.parse(new TextDecoder().decode(core.bytes(core.x.ch_read(lv, 4))));
self.onmessage = ({ data: m }: MessageEvent) => { try {
  if (m.t === 'level') { post({ t: 'done', res: read(m.lv) }); return; }
  core = new NLCore(m.wasm, m.sr); const x = core.x, net = new Uint8Array(m.net), p = x.ch_ptr(net.length); new Uint8Array(x.memory.buffer, p, net.length).set(net); if (!x.ch_load()) throw new Error('modele');
  // Une piste séparée n'a souvent pas de rythme net : ses temps viennent du morceau complet.
  let bt: Float32Array | null = null; if (m.mix) { core.cmd(['@smp', 2, m.sr, [m.mix]]); bt = core.floats(x.ch_tempo(2)); x.sample_free(2); }
  core.cmd(['@smp', 1, m.sr, [m.pcm]]); x.ch_begin(1); if (bt && bt.length > 6) { const b = bt.subarray(1); new Float64Array(x.memory.buffer, x.buf_ptr(b.length), b.length).set(b); x.ch_beats(b.length, bt[0]); }
  for (;;) { const k = x.ch_step(); if (k < 0) throw new Error('modele'); post({ t: 'prog', p: k }); if (k >= 1) break; } post({ t: 'done', res: read(m.lv) });
} catch (e: any) { post({ t: 'err', msg: String(e?.message ?? e) }); } };

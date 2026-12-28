// Séparation hors du fil principal : une fenêtre de 11 s à la fois. Chaque fenêtre est indépendante, alors plusieurs fils se partagent le morceau.
import { NLCore } from '../../../packages/audio-engine/src/core.js';
export type Dit = { t: 'pret' } | { t: 'pas'; i: number } | { t: 'fait'; i: number; y: Int16Array } | { t: 'err'; msg: string };
let core: any = null; const post = (m: Dit, tr: Transferable[] = []) => (self as any).postMessage(m, tr);
const pose = (b: Uint8Array) => { const p = core.x.ch_ptr(b.length); new Uint8Array(core.x.memory.buffer, p, b.length).set(b); };
self.onmessage = ({ data: m }: MessageEvent) => { try {
  if (m.t === 'modele') { core = new NLCore(m.wasm, 44100); pose(new Uint8Array(m.net)); if (!core.x.sep_load()) throw new Error('modele'); post({ t: 'pret' }); return; }
  pose(new Uint8Array(m.x.buffer)); if (!core.x.sep_ouvre()) throw new Error('fenetre');
  for (;;) { const n = core.x.sep_avance(); if (n) { const b = core.bytes(n); post({ t: 'fait', i: m.i, y: new Int16Array(b.buffer) }, [b.buffer]); break; } post({ t: 'pas', i: m.i }); }
} catch (e: any) { post({ t: 'err', msg: String(e?.message ?? e) }); } };

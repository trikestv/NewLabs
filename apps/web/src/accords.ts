// Trouve les accords d'un son en répartissant l'écoute sur plusieurs cœurs. Garde ensuite un fil ouvert pour relire le résultat avec plus ou moins de détail.
import { wasmBytes } from '@newlabs/audio-engine'; import { SR } from './separation.ts'; import type { Dit, Tour } from './accords.worker.ts';
let net: ArrayBuffer | null = null; export class Absent extends Error {}
export class Ecoute {
  private W: Worker[] = []; private lu: ((r: any) => void) | null = null; private mal: ((e: Error) => void) | null = null;
  /** `x` : le son à écouter, mono. `mix` : le morceau complet, pour ses temps, si `x` n'en est qu'une partie. */
  async cherche(x: Float32Array, mix: Float32Array | null, lv: number, prog: (p: number) => void): Promise<any> {
    if (!net) { const r = await fetch(new URL('modeles/accords-2.bin', document.baseURI)).catch(() => null); if (!r?.ok) throw new Absent(); net = await r.arrayBuffer(); } const N = Math.max(1, Math.min(4, (navigator.hardwareConcurrency || 2) - 1)); let T: Tour[] = [], reste = -1, fait = 0, tout = 1; const poids = (k: number) => (k ? 12 : 1), libre: Worker[] = [];
    await new Promise<void>((ok, non) => { this.mal = non; const donne = (w: Worker) => { const q = T.shift(); if (q) w.postMessage({ t: 'tour', ...q }, [q.x.buffer]); else libre.push(w); }, k = new Map<number, number>();
      for (let j = 0; j < N; j++) { const w = new Worker(new URL('./accords.worker.ts', import.meta.url), { type: 'module' }); this.W.push(w); w.onerror = e => { e.preventDefault(); this.mal?.(new Error(e.message)); };
        w.onmessage = ({ data: m }: MessageEvent<Dit>) => { if (m.t === 'err') this.mal?.(new Error(m.msg)); else if (m.t === 'pret') { if (j) donne(w); else w.postMessage({ t: 'son', sr: SR, pcm: x, mix }, mix ? [x.buffer, mix.buffer] : [x.buffer]); }
          else if (m.t === 'tours') { T = m.T.sort((a, b) => b.k - a.k); T.forEach(q => k.set(q.i, poids(q.k))); reste = T.length; tout = T.reduce((s, q) => s + poids(q.k), 0); prog(0.1); for (const q of libre.splice(0)) donne(q); donne(w); }
          else if (m.t === 'avis') { fait += k.get(m.i)!; prog(0.1 + (0.9 * fait) / tout); this.W[0].postMessage({ t: 'pose', i: m.i, y: m.y }, [m.y.buffer]); if (--reste === 0) ok(); else donne(w); } else if (m.t === 'lu') { this.lu?.(m.res); this.lu = null; } }; w.postMessage({ t: 'modele', wasm: wasmBytes, sr: SR, net }); } });
    this.W.splice(1).forEach(w => w.terminate()); return this.lis(lv); }
  lis(lv: number): Promise<any> { return new Promise((ok, non) => { this.lu = ok; this.mal = non; this.W[0].postMessage({ t: 'lis', lv }); }); }
  fin() { this.W.splice(0).forEach(w => w.terminate()); }
}

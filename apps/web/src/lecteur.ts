// Lecteur de pistes synchronisées : une seule horloge pour toutes, le son est envoyé par tranches de 0,5 s.
import { contexte, reveille } from '@newlabs/audio-engine'; export type Lane = { l: Int16Array; r: Int16Array | null; vol: number; mute: boolean; solo: boolean };
const SL = 22050; let shared: AudioContext | null = null, jouent = 0;
export class Player {
  ctx: AudioContext | null = null; playing = false; loop: [number, number] | null = null; onEnd = () => {};
  private gains: GainNode[] = []; private out: GainNode | null = null; private src = new Set<AudioBufferSourceNode>(); private q: { w: number; a: number; n: number }[] = []; private next = 0; private at = 0; private pos0 = 0; private tm: any = 0;
  /** Les échantillons sont rangés à demi-niveau (16384 = 1) pour garder les crêtes. */
  constructor(public lanes: Lane[], public sr: number, public len: number) {}
  get pos() { if (!this.playing || !this.ctx) return this.pos0; const t = this.ctx.currentTime - ((this.ctx as any).outputLatency || 0); let p = this.pos0; for (const x of this.q) if (x.w <= t) p = (x.a + Math.min(x.n, (t - x.w) * this.sr)) / this.sr; return p; }
  mix() { const solo = this.lanes.some(x => x.solo); this.lanes.forEach((x, i) => this.gains[i]?.gain.setTargetAtTime(x.mute || (solo && !x.solo) ? 0 : x.vol, this.ctx!.currentTime, 0.012)); }
  async play() { if (this.playing) return; this.ctx = shared ??= contexte({ sampleRate: this.sr }, () => jouent > 0); if (!(await reveille(this.ctx))) throw new Error('sortie audio absente'); if (this.playing) return; jouent++; this.out = this.ctx.createGain(); this.out.connect(this.ctx.destination); const solo = this.lanes.some(x => x.solo); this.gains = this.lanes.map(x => { const g = this.ctx!.createGain(); g.gain.value = x.mute || (solo && !x.solo) ? 0 : x.vol; g.connect(this.out!); return g; }); if (this.pos0 >= this.len / this.sr - 0.02) this.pos0 = this.loop?.[0] ?? 0; this.playing = true; this.from(this.pos0); this.tm = setInterval(() => this.fill(), 90); }
  private from(p: number) { this.pos0 = p; this.at = Math.floor(p * this.sr); this.q = []; this.next = this.ctx!.currentTime + 0.06; this.fill(); }
  private fill() { const c = this.ctx!; while (this.next < c.currentTime + 0.7) { const L = this.loop, le = L && this.at < L[1] * this.sr - 1 ? Math.floor(L[1] * this.sr) : this.len; if (this.at >= le) { if (L && le < this.len) { this.at = Math.floor(L[0] * this.sr); continue; } if (this.next < c.currentTime + 0.02) { this.stop(); this.onEnd(); } return; } const n = Math.min(SL, le - this.at); if (n < 1) return;
      this.lanes.forEach((x, i) => { const b = c.createBuffer(x.r ? 2 : 1, n, this.sr); for (let k = 0; k < (x.r ? 2 : 1); k++) { const s = k ? x.r! : x.l, d = b.getChannelData(k), a = this.at; for (let j = 0; j < n; j++) d[j] = s[a + j] / 16384; } const s = c.createBufferSource(); s.buffer = b; s.connect(this.gains[i]); s.start(this.next); this.src.add(s); s.onended = () => { this.src.delete(s); s.disconnect(); }; });
      this.q.push({ w: this.next, a: this.at, n }); if (this.q.length > 8) this.q.shift(); this.next += n / this.sr; this.at += n; if (L && this.at >= le && le < this.len) this.at = Math.floor(L[0] * this.sr); } }
  private hush() { jouent = Math.max(0, jouent - 1); clearInterval(this.tm); this.src.forEach(s => { s.onended = null; try { s.stop(); } catch { /* déjà fini */ } }); this.src.clear(); this.out?.disconnect(); }
  pause() { if (!this.playing) return; const p = this.pos; this.playing = false; this.hush(); this.pos0 = p; }
  stop() { if (this.playing) this.hush(); this.playing = false; this.pos0 = this.loop?.[0] ?? 0; }
  seek(p: number) { p = Math.max(0, Math.min(this.len / this.sr, p)); if (!this.playing) { this.pos0 = p; return; } this.src.forEach(s => { s.onended = null; try { s.stop(); } catch { /* déjà fini */ } }); this.src.clear(); this.from(p); }
}

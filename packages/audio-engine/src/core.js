// Pont vers le moteur WebAssembly. Le même code tourne dans l'AudioWorklet, en secours sur le thread principal et pour l'export hors ligne.
export class NLCore {
  constructor(bytes, sr) { this.x = (bytes instanceof WebAssembly.Instance ? bytes : new WebAssembly.Instance(bytes instanceof WebAssembly.Module ? bytes : new WebAssembly.Module(bytes), {})).exports; this.sr = sr; this.x.init(sr); this.rec = null; this.view(); }
  view() { const m = this.x.memory.buffer; if (m === this.m && m.byteLength) return; this.m = m; this.i = [0, 1].map(c => new Float32Array(m, this.x.in_ptr(c), 128)); this.o = [0, 1].map(c => new Float32Array(m, this.x.out_ptr(c), 128)); if (this.x.memory.buffer !== m) { this.m = null; this.view(); } }
  cmd(a) {
    const x = this.x, op = a[0];
    if (op === '@batch') { for (const c of a[1]) this.cmd(c); return; }
    if (op === '@buf') { const p = x.buf_ptr(a[1].length); new Float64Array(x.memory.buffer, p, a[1].length).set(a[1]); return x[a[2]](...a.slice(3)); }
    if (op === '@smp') { const [, id, sr, ch] = a; x.sample_new(id, ch.length, ch[0].length, sr); ch.forEach((d, c) => { const p = x.sample_ptr(id, c); new Float32Array(x.memory.buffer, p, d.length).set(d); }); return; }
    if (op === '@bank') { const [, id, ch, sr, n] = a; (this.bp ??= {})[id] = x.bank_new(id, n / ch, ch, sr); return; }
    if (op === '@bankd') { const [, id, i, d] = a; new Int16Array(x.memory.buffer, this.bp[id] + i * 2, d.length).set(d); return; }
    if (op === '@mono') { this.mono = !!a[1]; return; }
    if (op === '@rec') { this.rec = a[1] ? { l: new Float32Array(4096), r: new Float32Array(4096), n: 0, b: -1, w: x.wraps(), st: a[2] } : null; return; }
    return x[op](...a.slice(1));
  }
  floats(n) { const p = this.x.res_ptr(); return new Float32Array(this.x.memory.buffer, p, n).slice(); }
  bytes(n) { const p = this.x.txt_ptr(); return new Uint8Array(this.x.memory.buffer, p, n).slice(); }
  json(op) { const n = this.x[op](); return JSON.parse(new TextDecoder().decode(this.bytes(n))); }
  sample(id) { const x = this.x, n = x.sample_len(id); return Array.from({ length: x.sample_ch(id) }, (_, c) => new Float32Array(x.memory.buffer, x.sample_ptr(id, c), n).slice()); }
  /** Micro mono sur une entrée stéréo : garde le côté qui porte le son, ou la moyenne des deux. */
  center(a, b) {
    const e = (this.mi ??= { a: 0, b: 0, x: 0.5, y: 0.5, o: new Float32Array(128) }), o = e.o; let p = 0, q = 0; for (let i = 0; i < a.length; i++) { p = Math.max(p, Math.abs(a[i])); q = Math.max(q, Math.abs(b[i])); }
    e.a = Math.max(p, e.a * 0.995); e.b = Math.max(q, e.b * 0.995); const hi = Math.max(e.a, e.b), one = hi > 1e-3 && Math.min(e.a, e.b) < hi * 0.08, x = hi <= 1e-3 ? e.x : one ? +(e.a > e.b) : 0.5, y = hi <= 1e-3 ? e.y : one ? 1 - x : 0.5;
    for (let i = 0; i < a.length; i++) { e.x += (x - e.x) * 0.004; e.y += (y - e.y) * 0.004; o[i] = a[i] * e.x + b[i] * e.y; } return o;
  }
  /** Traite 128 échantillons ; `post` reçoit les morceaux enregistrés. */
  step(il, ir, ol, or, post) {
    if (il && ir && ir !== il && this.mono !== false) il = ir = this.center(il, ir);
    const x = this.x; this.view(); if (il) { this.i[0].set(il); this.i[1].set(ir || il); } else { this.i[0].fill(0); this.i[1].fill(0); }
    const r = this.rec; let b = 0, roll = 0; if (r) { b = x.beat(); roll = x.rolling(); }
    x.process(); this.view(); ol.set(this.o[0]); if (or) or.set(this.o[1]);
    if (r && roll) { if (r.b < 0) r.b = b; r.l.set(il || this.i[0], r.n); r.r.set(ir || il || this.i[1], r.n); r.n += 128; const w = x.wraps(); if (r.n >= 4096 || w !== r.w) { this.flush(post, w !== r.w); r.w = w; } }
  }
  flush(post, wrap) { const r = this.rec; if (!r || !r.n) return; post({ t: 'rec', b: r.b, wrap: !!wrap, l: r.l.slice(0, r.n), r: r.st ? r.r.slice(0, r.n) : null }); r.n = 0; r.b = -1; }
  stats() { const x = this.x, n = x.meters(), m = this.floats(n), s = x.spectrum(), sp = this.floats(s); return { t: 'm', b: x.beat(), roll: x.rolling(), cin: x.counting(), m, sp }; }
}

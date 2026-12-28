class NLProcessor extends AudioWorkletProcessor {
  constructor(o) { super(); this.c = new NLCore(o.processorOptions.bytes, sampleRate); this.c.cmd(['set_repos', 1]); this.k = 0; this.t = 0; this.n = 0; this.z = new Float32Array(128); const post = (d) => this.port.postMessage(d); this.post = post;
    this.port.onmessage = (e) => { const a = e.data; if (a[0] === '@stoprec') { this.c.flush(post); this.c.cmd(['@rec', 0]); post({ t: 'recend' }); return; } if (a[0] === '@ask') { post({ t: 'ans', id: a[1], v: this.c.cmd(a[2]) }); return; } this.c.cmd(a); }; }
  process(inp, out) { const i = inp[0], o = out[0], n = o[0].length, a = Date.now(); for (let p = 0; p + 128 <= n; p += 128) { const s = (b) => (n === 128 ? b : b.subarray(p, p + 128)); this.c.step(i && i[0] ? s(i[0]) : null, i && i[1] ? s(i[1]) : null, s(o[0]), o[1] ? s(o[1]) : this.z, this.post); this.k += 128; this.n += 128; } this.t += Date.now() - a;
    if (this.k >= sampleRate / 30) { this.k = 0; const s = this.c.stats(); if (this.n >= sampleRate) { this.load = this.t / (this.n / sampleRate * 1000); this.t = 0; this.n = 0; } s.load = this.load || 0; this.port.postMessage(s, [s.m.buffer, s.sp.buffer]); } return true; }
}
registerProcessor('newlabs', NLProcessor);

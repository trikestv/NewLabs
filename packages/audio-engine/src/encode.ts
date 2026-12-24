// Encodage des exports : WAV, FLAC, MP3 et, quand le navigateur sait le faire, OGG et M4A.
import { encodeWav, type Pcm } from '@newlabs/project-format';
import { analyze } from './host.ts';
export type Fmt = 'wav' | 'flac' | 'mp3' | 'ogg' | 'm4a';
const wait = () => new Promise(r => setTimeout(r, 0));
export async function encMp3(p: Pcm, kbps: number, prog?: (x: number) => void): Promise<Uint8Array> {
  const { Mp3Encoder } = await import('@breezystack/lamejs'); const st = p.ch.length > 1, e = new Mp3Encoder(st ? 2 : 1, p.sr, kbps), n = p.ch[0].length, B = 1152, out: Uint8Array[] = [], i16 = (f: Float32Array, a: number) => { const o = new Int16Array(Math.min(B, n - a)); for (let i = 0; i < o.length; i++) o[i] = Math.max(-1, Math.min(1, f[a + i])) * 32767; return o; };
  let t = performance.now(); for (let a = 0; a < n; a += B) { const b = st ? e.encodeBuffer(i16(p.ch[0], a), i16(p.ch[1], a)) : e.encodeBuffer(i16(p.ch[0], a)); if (b.length) out.push(new Uint8Array(b)); if (performance.now() - t > 40) { prog?.(a / n); await wait(); t = performance.now(); } } const z = e.flush(); if (z.length) out.push(new Uint8Array(z)); return join(out);
}
const join = (a: Uint8Array[]) => { const o = new Uint8Array(a.reduce((s, x) => s + x.length, 0)); let p = 0; for (const x of a) { o.set(x, p); p += x.length; } return o; };
export async function canEncode(f: Fmt): Promise<boolean> { if (f === 'wav' || f === 'flac' || f === 'mp3') return true; if (!('AudioEncoder' in globalThis)) return false; try { const { canEncodeAudio } = await import('mediabunny'); return await canEncodeAudio(f === 'ogg' ? 'opus' : 'aac', { numberOfChannels: 2, sampleRate: 48000, bitrate: 192000 }); } catch { return false; } }
export async function encMedia(p: Pcm, f: 'ogg' | 'm4a', kbps: number): Promise<Uint8Array> {
  const M = await import('mediabunny'), target = new M.BufferTarget(), out = new M.Output({ format: f === 'ogg' ? new M.OggOutputFormat() : new M.Mp4OutputFormat(), target }), src = new M.AudioBufferSource({ codec: f === 'ogg' ? 'opus' : 'aac', bitrate: kbps * 1000 }); out.addAudioTrack(src); await out.start();
  const b = new AudioBuffer({ length: p.ch[0].length, numberOfChannels: p.ch.length, sampleRate: p.sr }); p.ch.forEach((c, i) => b.copyToChannel(c as any, i)); await src.add(b); await out.finalize(); return new Uint8Array(target.buffer!);
}
export async function encode(p: Pcm, f: Fmt, o: { bits: 16 | 24 | 32; kbps: number }, prog?: (x: number) => void): Promise<Uint8Array> { return f === 'wav' ? encodeWav(p, o.bits) : f === 'flac' ? analyze.flac(p, o.bits === 16 ? 16 : 24) : f === 'mp3' ? encMp3(p, o.kbps, prog) : encMedia(p, f, o.kbps); }

// Banques de sons réels : téléchargées à la demande, gardées hors ligne, recalées puis converties en 16 bits.
import meta from './banks.json'; import type { BankZone } from './sync.ts';
type Meta = { ch: number; sec: number; z: BankZone[] }; export const BANKS = meta as unknown as Record<string, Meta>;
export type Bank = { ch: number; sr: number; d: Int16Array; zones: number[] };
export const bankCache: { get: (k: string) => Promise<ArrayBuffer | undefined>; set: (k: string, b: ArrayBuffer) => Promise<any> } = { get: async () => undefined, set: async () => {} };
/** Banques refaites depuis : l'ancienne copie gardée hors ligne ne sert plus. */
const REV: Record<string, number> = { kit_acoustic: 2, kit_boombap: 2, kit_lofi: 2 }, ready = new Map<string, Bank>(), wait = new Map<string, Promise<Bank | null>>(); export const bankReady = (n: string) => ready.get(n);
export const progress = new Map<string, number>(); export const onProgress = new Set<() => void>(); const note = (n: string, v: number | null) => { if (v === null) progress.delete(n); else progress.set(n, v); onProgress.forEach(f => f()); };
async function bytes(n: string): Promise<ArrayBuffer> {
  const k = `bank:${REV[n] ?? 1}:${n}`, c = await bankCache.get(k).catch(() => undefined); if (c?.byteLength) return c;
  const r = await fetch(new URL(`sounds/${n}.mp3`, document.baseURI)); if (!r.ok || !r.body) throw new Error('HTTP ' + r.status); const total = +(r.headers.get('content-length') ?? 0) || BANKS[n].sec * 15000, rd = r.body.getReader(), out: Uint8Array[] = []; let got = 0;
  for (;;) { const { done, value } = await rd.read(); if (done) break; out.push(value); got += value.length; note(n, Math.min(0.9, (got / total) * 0.9)); } const b = new Uint8Array(got); let p = 0; for (const x of out) { b.set(x, p); p += x.length; } await bankCache.set(k, b.buffer).catch(() => {}); return b.buffer;
}
/** Décode et recale : chaque fichier commence par un clic à 0,1 s, car les navigateurs ne coupent pas tous le début d'un MP3 au même endroit. */
export function toBank(n: string, ch: Float32Array[], sr: number): Bank { const m = BANKS[n]; let k = 0, pk = 0; const e = Math.floor(sr * 0.25); for (let i = 0; i < e; i++) { const v = Math.abs(ch[0][i]); if (v > pk) { pk = v; k = i; } } const off = k / sr - 0.1, C = m.ch, L = ch[0].length, d = new Int16Array(L * C); for (let c = 0; c < C; c++) { const s = ch[Math.min(c, ch.length - 1)]; for (let i = 0; i < L; i++) d[i * C + c] = Math.max(-1, Math.min(1, s[i])) * 32767; }
  const zones = m.z.flatMap(z => [z.a + off, z.b + off, z.r ?? 60, z.p !== undefined ? 36 + z.p : z.k![0], z.p !== undefined ? 36 + z.p : z.k![1], z.v[0], z.v[1], z.rr ?? 0, z.l ? z.a + z.l[0] + off : 0, z.l ? z.a + z.l[1] + off : 0, z.rel ?? 0, z.g ?? 1]); return { ch: C, sr, d, zones }; }
export function loadBank(n: string): Promise<Bank | null> { const r = ready.get(n); if (r) return Promise.resolve(r); if (!BANKS[n] || typeof OfflineAudioContext === 'undefined') return Promise.resolve(null); let w = wait.get(n); if (w) return w;
  w = (async () => { note(n, 0); try { const raw = await bytes(n); note(n, 0.93); const a = await new OfflineAudioContext(2, 1, 44100).decodeAudioData(raw.slice(0)), b = toBank(n, Array.from({ length: a.numberOfChannels }, (_, c) => a.getChannelData(c)), a.sampleRate); ready.set(n, b); failed.delete(n); return b; } catch (e) { failed.add(n); return null; } finally { note(n, null); wait.delete(n); } })(); wait.set(n, w); return w; }
export const failed = new Set<string>();

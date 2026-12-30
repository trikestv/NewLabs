// Images reçues : au-delà de 1 Mo, un PNG ou un JPEG est converti en WebP et ramené à 1600 px au plus. Seule la version légère est gardée.
// Les convertisseurs (dossier codecs) sont en WebAssembly : rien à installer chez l'hébergeur.
import fs from 'node:fs'; import path from 'node:path'; import { Worker } from 'node:worker_threads';
export const LOURD = 1e6; const PIXELS = 50e6;
/** Taille de l'image, lue dans son en-tête, sans la décoder : une image géante ne doit pas remplir la mémoire. `non` : à laisser telle quelle (animée, ou couleurs d'imprimerie). */
export function mesure(b, mime) {
  if (mime === 'image/png') { if (b.length < 33 || b.toString('latin1', 12, 16) !== 'IHDR') return null; const i = b.indexOf('acTL'), d = b.indexOf('IDAT'); return { l: b.readUInt32BE(16), h: b.readUInt32BE(20), non: i > 0 && (d < 0 || i < d) }; }
  for (let i = 2; i + 9 < b.length;) { if (b[i] !== 0xff) return null; const m = b[i + 1]; if (m === 0xff) { i++; continue; } if (m >= 0xc0 && m <= 0xcf && m !== 0xc4 && m !== 0xc8 && m !== 0xcc) return { h: b.readUInt16BE(i + 5), l: b.readUInt16BE(i + 7), non: b[i + 9] > 3 }; if (m === 0xd8 || m === 0x01 || (m >= 0xd0 && m <= 0xd7)) { i += 2; continue; } i += 2 + b.readUInt16BE(i + 2); } return null;
}
/** Réduit à `cote` pixels au plus, chaque pixel étant la moyenne de ceux qu'il remplace. La transparence compte dans la moyenne : pas de liseré sombre. */
export function reduit(im, cote) {
  const { width: L, height: H, data: s } = im, k = cote / Math.max(L, H); if (k >= 1) return im; const l = Math.max(1, Math.round(L * k)), h = Math.max(1, Math.round(H * k)), t = new Float32Array(l * 4), o = new Uint8ClampedArray(l * h * 4), px = L / l, py = H / h, X = new Int32Array(l + 1).map((_, i) => Math.min(L, Math.round(i * px))), Y = new Int32Array(h + 1).map((_, i) => Math.min(H, Math.round(i * py)));
  for (let y = 0; y < h; y++) { t.fill(0); for (let j = Y[y]; j < Y[y + 1]; j++) for (let x = 0, p = j * L * 4; x < l; x++) { let r = 0, g = 0, b = 0, a = 0; for (const f = X[x + 1] * 4 + j * L * 4; p < f; p += 4) { const q = s[p + 3]; r += s[p] * q; g += s[p + 1] * q; b += s[p + 2] * q; a += q; } t[x * 4] += r; t[x * 4 + 1] += g; t[x * 4 + 2] += b; t[x * 4 + 3] += a; } for (let x = 0; x < l; x++) { const a = t[x * 4 + 3], i = (y * l + x) * 4; if (a) { o[i] = t[x * 4] / a; o[i + 1] = t[x * 4 + 1] / a; o[i + 2] = t[x * 4 + 2] / a; } o[i + 3] = a / ((X[x + 1] - X[x]) * (Y[y + 1] - Y[y])); } }
  return { width: l, height: h, data: o };
}
/** Une seule conversion à la fois : dix photos envoyées ensemble ne prennent pas dix fois la mémoire. */
let file = Promise.resolve();
/** Écrit la version légère dans `sortie`. Renvoie son poids, ou null s'il vaut mieux garder l'image d'origine. */
export function allege(source, sortie, mime) {
  const fait = async () => {
    const n = fs.statSync(source).size; if (n <= LOURD || !['image/png', 'image/jpeg'].includes(mime)) return null; const m = mesure(fs.readFileSync(source), mime); if (!m || m.non || m.l * m.h > PIXELS || !m.l || !m.h) return null;
    const w = new Worker(new URL('./image.worker.js', import.meta.url), { workerData: { source, sortie, mime, cible: LOURD } }); let garde;
    try { const r = await new Promise((ok, non) => { w.once('message', ok); w.once('error', non); w.once('exit', () => non(new Error('Conversion interrompue.'))); garde = setTimeout(() => non(new Error('Conversion trop longue.')), 60e3); }); if (r.size < n) return r.size; } catch { /* image abîmée ou trop particulière : elle reste comme elle est */ } finally { clearTimeout(garde); void w.terminate(); }
    fs.rmSync(sortie, { force: true }); return null;
  }; const r = file.then(fait); file = r.catch(() => {}); return r;
}

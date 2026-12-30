// Convertit une image dans son propre fil : le serveur continue de répondre, et la mémoire est rendue à la fin.
import fs from 'node:fs'; import path from 'node:path'; import { parentPort, workerData } from 'node:worker_threads';
import jpeg from './codecs/mozjpeg_dec.js'; import webp from './codecs/webp_enc.js'; import png, { decode as litPng } from './codecs/squoosh_png.js'; import { reduit } from './images.js';
globalThis.ImageData ??= class ImageData { constructor(data, width, height) { this.data = data; this.width = width; this.height = height; } };
const D = path.join(import.meta.dirname, 'codecs'), wasm = f => new WebAssembly.Module(fs.readFileSync(path.join(D, f))), charge = (fabrique, f) => fabrique({ noInitialRun: true, instantiateWasm: (imports, ok) => { const i = new WebAssembly.Instance(wasm(f), imports); ok(i); return i.exports; } });
const REGLES = { quality: 86, target_size: 0, target_PSNR: 0, method: 4, sns_strength: 50, filter_strength: 60, filter_sharpness: 0, filter_type: 1, partitions: 0, segments: 4, pass: 1, show_compressed: 0, preprocessing: 0, autofilter: 0, partition_limit: 0, alpha_compression: 1, alpha_filtering: 1, alpha_quality: 100, lossless: 0, exact: 0, image_hint: 0, emulate_jpeg_size: 0, thread_level: 0, low_memory: 0, near_lossless: 100, use_delta_palette: 0, /* des contours colorés plus nets */ use_sharp_yuv: 1 };
const { source, sortie, mime, cible } = workerData, brut = fs.readFileSync(source); let im;
if (mime === 'image/jpeg') im = (await charge(jpeg, 'mozjpeg_dec.wasm')).decode(brut, /* une photo de téléphone prise debout reste debout */ true); else { await png(wasm('squoosh_png_bg.wasm')); im = litPng(brut); } if (!im) throw new Error('Image illisible.');
const enc = await charge(webp, 'webp_enc.wasm'); let r = null;
// D'abord la meilleure qualité. Si l'image reste trop lourde (une photo pleine de détails), on descend d'un cran, puis on réduit.
for (const [cote, quality] of [[1600, 86], [1600, 76], [1200, 76]]) { im = reduit(im, cote); r = enc.encode(im.data, im.width, im.height, { ...REGLES, quality }); if (!r) throw new Error('Conversion impossible.'); if (r.length <= cible) break; }
fs.writeFileSync(sortie, r); parentPort.postMessage({ size: r.length, l: im.width, h: im.height });

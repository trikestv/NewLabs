import { defineConfig, type Plugin } from 'vite'; import react from '@vitejs/plugin-react'; import fs from 'node:fs'; import path from 'node:path'; import { createHash } from 'node:crypto';
const eng = path.resolve(import.meta.dirname, '../../packages/audio-engine/src');
const worklet = () => fs.readFileSync(eng + '/core.js', 'utf8').replace('export class', 'class') + '\n' + fs.readFileSync(eng + '/worklet-tail.js', 'utf8');
/** Le WebAssembly voyage en base64 dans le JS (un seul fichier à servir) ; le worklet sort aussi en fichier séparé. */
export const newlabs = (): Plugin => ({ name: 'newlabs', enforce: 'pre',
  resolveId(id) { if (id.endsWith('.wasm?b64')) return path.join(eng, path.basename(id)); if (id.endsWith('ondes.bin?b64')) return path.join(eng, '../dsp/src/ondes.bin?b64'); },
  load(id) { if (id.endsWith('?b64')) return `export default ${JSON.stringify(fs.readFileSync(id.slice(0, -4)).toString('base64'))}`; },
  configureServer(s) { s.middlewares.use((q, r, n) => { if (q.url?.split('?')[0].endsWith('/nl-worklet.js')) { r.setHeader('Content-Type', 'text/javascript'); r.end(worklet()); } else n(); }); },
  generateBundle(_, b) { this.emitFile({ type: 'asset', fileName: 'nl-worklet.js', source: worklet() });
    // Service worker : la liste des fichiers de l'interface est écrite ici ; le calcul IA (gros fichiers) n'est gardé qu'après un premier usage.
    const files = ['index.html', 'favicon.png', 'icone-192.png', 'manifest.webmanifest', 'nl-worklet.js', ...Object.keys(b).filter(f => !/ort-|\.map$/.test(f) && f !== 'index.html')], v = JSON.parse(fs.readFileSync(path.resolve(import.meta.dirname, 'package.json'), 'utf8')).version, h = createHash('sha256').update(files.join()).digest('hex').slice(0, 8); this.emitFile({ type: 'asset', fileName: 'sw.js', source: fs.readFileSync(path.resolve(import.meta.dirname, 'src/sw.js'), 'utf8').replace('__V__', v + '-' + h).replace('__FILES__', JSON.stringify([...new Set(files)])) }); } });
/** Isolation du site : permet au calcul IA sur processeur d'utiliser plusieurs cœurs. À reproduire chez l'hébergeur (voir README). */
const headers = { 'Cross-Origin-Opener-Policy': 'same-origin', 'Cross-Origin-Embedder-Policy': 'require-corp' };
export default defineConfig({ base: './', worker: { format: 'es' }, preview: { headers }, plugins: [newlabs(), react()], define: { __DOWNLOAD_URL__: JSON.stringify(process.env.NEWLABS_DOWNLOAD_URL ?? 'https://github.com/trikestv/NewLabs/releases/latest/download/NewLabs-Setup.exe'), __VERSION__: JSON.stringify(JSON.parse(fs.readFileSync(path.resolve(import.meta.dirname, 'package.json'), 'utf8')).version) }, build: { target: 'es2022', chunkSizeWarningLimit: 3000, assetsInlineLimit: 0 }, server: { port: 5173, headers } });

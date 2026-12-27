// La page du plugin FL Studio : `npm run build:plugin`. Elle est ensuite rangée dans le plugin lui-même (packages/plugin/build.rs), donc sans service worker ni fichiers publics.
import { defineConfig } from 'vite'; import react from '@vitejs/plugin-react'; import base, { newlabs } from './vite.config.ts'; import path from 'node:path';
const { resolveId, load } = newlabs(), src = path.resolve(import.meta.dirname, 'src').replace(/\\/g, '/');
export default defineConfig({ base: './', publicDir: false, plugins: [{ name: 'newlabs', enforce: 'pre', resolveId, load }, react()], define: (base as any).define,
  build: { target: 'es2022', outDir: 'dist-plugin', emptyOutDir: true, assetsInlineLimit: 0, chunkSizeWarningLimit: 4000, rolldownOptions: { input: path.resolve(import.meta.dirname, 'plugin.html'),
    /* Le plugin ne prend que ce dont il se sert : nos fichiers n'ont pas d'effet à l'import, sauf ceux qui démarrent la page. */
    treeshake: { moduleSideEffects: (id: string) => { const p = id.replace(/\\/g, '/'); return !p.startsWith(src) || /\.css$|\/plugin\/|\/store\.ts$/.test(p); } } } } });

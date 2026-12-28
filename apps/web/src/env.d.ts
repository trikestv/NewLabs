/// <reference types="vite/client" />
declare module '*?b64' { const s: string; export default s; }
declare module '*/core.js' { export const NLCore: any; }
declare const __DOWNLOAD_URL__: string; declare const __VERSION__: string; declare const __SERVER__: string; declare const __CLE__: string;
interface Window { claude?: { use(n: string): Promise<any>; hot?: any }; __TAURI__?: any; NewLabsAndroid?: { ouvre(url: string): void; debut(nom: string, mime: string): string; morceau(id: string, b64: string): boolean; fin(id: string): string } }
declare module '*.webp' { const url: string; export default url }

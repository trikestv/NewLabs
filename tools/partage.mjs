// Images d'un lien envoyé par message (WhatsApp, Discord, iMessage…) : une par page, 1200 × 630, avec une vraie capture du site. Le texte vient de pages.ts.
// À refaire quand un titre ou une capture change : CHROME_PATH=… node --experimental-strip-types tools/partage.mjs
import { chromium } from '@playwright/test'; import fs from 'node:fs'; import path from 'node:path'; import { imageDe, PAGES } from '../apps/web/pages.ts';
const R = path.resolve(import.meta.dirname, '../apps/web'), D = path.join(R, 'public'), b64 = (f, t) => `data:${t};base64,${fs.readFileSync(f).toString('base64')}`, police = path.resolve(import.meta.dirname, '../node_modules/@fontsource-variable/inter/files/inter-latin-wght-normal.woff2');
const b = await chromium.launch({ executablePath: process.env.CHROME_PATH }), p = await b.newPage({ viewport: { width: 1200, height: 630 } }); fs.mkdirSync(path.join(D, 'partage'), { recursive: true }); let n = 0;
for (const x of PAGES) {
  const vue = path.join(D, 'vues', x.vue?.[0] ?? 'studio-de-musique-en-ligne.webp'), t = x.h1.length > 62 ? 44 : x.h1.length > 44 ? 50 : 58;
  await p.setContent(`<style>@font-face{font-family:I;font-weight:100 900;src:url(${b64(police, 'font/woff2')})}*{box-sizing:border-box;margin:0}body{width:1200px;height:630px;background:#08080C;color:#F3F3F7;font-family:I;overflow:hidden;position:relative}
  .m{position:absolute;left:64px;top:60px;display:flex;align-items:center;gap:16px;font-weight:720;font-size:32px;letter-spacing:-.02em}.m img{width:56px;height:56px}h1{position:absolute;left:64px;top:176px;width:500px;font-size:${t}px;line-height:1.1;letter-spacing:-.035em;font-weight:760;text-wrap:balance}p{position:absolute;left:64px;bottom:60px;font-size:24px;color:#A3A3B5}
  .v{position:absolute;left:624px;top:76px;width:980px;border-radius:16px;box-shadow:0 0 0 1px #2A2A36,0 24px 80px #000}</style><div class="m"><img src="${b64(path.join(D, 'icone-192.png'), 'image/png')}">NewLabs</div><h1>${x.h1}</h1><p>${x.l === 'fr' ? 'Gratuit, sur newlabs.fr' : 'Free, at newlabs.fr'}</p><img class="v" src="${b64(vue, 'image/webp')}">`);
  await p.evaluate(() => Promise.all([document.fonts.ready, ...[...document.images].map(i => i.decode())])); const f = path.join(D, imageDe(x.u, x.l)); await p.screenshot({ path: f, type: 'jpeg', quality: 84 }); n += fs.statSync(f).size;
}
await b.close(); console.log(`${PAGES.length} images, ${Math.round(n / 1000)} ko`);

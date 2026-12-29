// S'entendre en direct : le micro (simulé par Chrome) traverse les effets de la piste armée et revient dans le casque.
import { expect, test, type Page } from '@playwright/test'; import http from 'node:http'; const errs: string[] = [];
test.beforeEach(({ page }) => { errs.length = 0; page.on('pageerror', e => errs.push(e.message)); }); test.afterEach(() => { expect(errs).toEqual([]); });
const voix = async (p: Page) => { await p.setViewportSize({ width: 1360, height: 860 }); await p.goto('/#projets'); await p.getByRole('button', { name: /Poser sa voix/ }).click(); await p.waitForSelector('.tline'); }, tete = (p: Page, n: string) => p.locator('.th').filter({ hasText: n }).first(), B = (p: Page) => p.locator('.tl2 .ec');
/** Plus haut niveau vu sur une piste pendant une seconde et demie. */
const niveau = (p: Page, n: string) => tete(p, n).locator('.vu i').first().evaluate(async e => { let m = 0; for (let i = 0; i < 50; i++) { m = Math.max(m, parseFloat((e as HTMLElement).style.getPropertyValue('--l')) || 0); await new Promise(r => setTimeout(r, 30)); } return m; });

test('m’entendre : un bouton, la voix passe par la piste, l’enregistrement marche avec', async ({ page: p }) => {
  await voix(p); expect(await niveau(p, 'Voix lead')).toBe(0); await p.keyboard.press('h'); await expect(B(p)).toHaveAttribute('aria-pressed', 'true'); await expect(p.locator('.toast')).toContainText('casque'); expect(await niveau(p, 'Voix lead')).toBeGreaterThan(0.2); await expect(tete(p, 'Voix lead').getByRole('button', { name: 'Armer Voix lead' })).toHaveAttribute('aria-pressed', 'true');
  await p.getByRole('tab', { name: 'Micro' }).click(); const e = p.locator('.ent'); await expect(e).toContainText('Sur « Voix lead »'); await expect(e).toContainText(/Retard\s: environ \d+ ms/); await expect(e).toContainText('Le débruiteur ne joue pas en direct'); if (process.env.VUES) await p.screenshot({ path: process.env.VUES + '/ec1.png' });
  // Le volume de sa voix, puis une autre piste
  const v = e.getByRole('slider', { name: 'Ma voix' }), fort = await niveau(p, 'Voix lead'); await v.focus(); for (let i = 0; i < 40; i++) await p.keyboard.press('ArrowDown'); await expect.poll(() => niveau(p, 'Voix lead')).toBeLessThan(fort - 0.1); await tete(p, 'Backs').getByRole('button', { name: 'Armer Backs' }).click(); await expect(e).toContainText('Sur « Backs »'); await expect.poll(() => niveau(p, 'Voix lead')).toBeLessThan(0.02);
  // Une prise pendant qu'on s'entend, puis on coupe : le micro ouvert pour ça se referme
  await p.locator('#cin').selectOption('0'); await p.locator('.recb').click(); await p.waitForTimeout(1800); await p.locator('.recb').click(); await expect(p.locator('.clip')).toHaveCount(1); await expect(B(p)).toHaveAttribute('aria-pressed', 'true'); await tete(p, 'Backs').getByRole('button', { name: 'M’entendre sur Backs' }).click(); await expect(B(p)).toHaveAttribute('aria-pressed', 'false'); await expect(p.getByRole('button', { name: 'Activer le micro' })).toBeVisible();
});
test('m’entendre : désarmer, annuler ou changer de projet coupe le retour', async ({ page: p }) => {
  await voix(p); await B(p).click(); await expect(B(p)).toHaveAttribute('aria-pressed', 'true'); await tete(p, 'Voix lead').getByRole('button', { name: 'Armer Voix lead' }).click(); await expect(B(p)).toHaveAttribute('aria-pressed', 'false'); await B(p).click(); await expect(B(p)).toHaveAttribute('aria-pressed', 'true'); await p.goto('/#projets'); await p.getByRole('button', { name: /Poser sa voix/ }).click(); await p.waitForSelector('.tline'); await expect(B(p)).toHaveAttribute('aria-pressed', 'false');
});
test('m’entendre : un larsen est coupé tout seul', async ({ page: p }) => {
  await p.addInitScript(() => { navigator.mediaDevices.getUserMedia = async () => { const c = new AudioContext(), o = c.createOscillator(), g = c.createGain(), d = c.createMediaStreamDestination(); o.frequency.value = 2400; g.gain.value = 1.4; o.connect(g).connect(d); o.start(); await c.resume(); return d.stream; }; });
  await voix(p); await B(p).click(); await expect(p.locator('.toast.bad')).toContainText('sifflement', { timeout: 15000 }); await expect(B(p)).toHaveAttribute('aria-pressed', 'false');
});
test('m’entendre : sur téléphone, le bouton tient dans la barre', async ({ page: p }) => {
  await voix(p); await p.setViewportSize({ width: 360, height: 760 }); await expect(B(p)).toBeVisible(); const r = await p.locator('.tl2').evaluate(e => [...e.children].map(c => c.getBoundingClientRect()).filter(c => c.width).every((c, i, L) => c.right <= innerWidth + 0.5 && c.left >= 0 && (!i || c.left >= L[i - 1].right - 0.5))); expect(r).toBe(true); expect(await p.evaluate(() => document.documentElement.scrollWidth <= innerWidth)).toBe(true); await B(p).click(); await expect(B(p)).toHaveAttribute('aria-pressed', 'true'); if (process.env.VUES) await p.screenshot({ path: process.env.VUES + '/ec2.png' });
});

test('fichier du moteur sans réponse : la copie de la page prend le relais, la prise démarre', async ({ page: p }) => {
  /* un vrai serveur : Playwright ne voit pas passer ce fichier-là */ let vu = 0; const S = http.createServer((q, r) => { if (q.url!.includes('nl-worklet.js')) { vu++; return; } http.get({ host: 'localhost', port: 4173, path: q.url }, z => { r.writeHead(z.statusCode!, z.headers); z.pipe(r); }).on('error', () => r.destroy()); }); await new Promise<void>(ok => S.listen(8791, '127.0.0.1', ok));
  try { await p.goto('http://127.0.0.1:8791/#projets'); await p.getByRole('button', { name: /Poser sa voix/ }).click(); await p.waitForSelector('.tline'); await p.locator('.recb').click(); await expect(p.locator('.pos')).toContainText(/^1\.[2-4]\./, { timeout: 25000 }); expect(vu).toBe(1); await p.keyboard.press('Space'); await expect(p.locator('.toast')).toContainText('Prise enregistrée'); } finally { S.closeAllConnections(); S.close(); }
});

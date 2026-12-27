// Moteur natif de l'application Windows, avec une carte son d'essai : la page parle au vrai moteur Rust, sans passer par le navigateur.
import { expect, test, type Page } from '@playwright/test'; import { spawn, type ChildProcess } from 'node:child_process';
const PORT = 8799, errs: string[] = []; let P: ChildProcess;
test.beforeAll(async () => { P = spawn('packages/natif/target/release/examples/pont', [String(PORT)], { stdio: ['ignore', 'pipe', 'inherit'] }); await new Promise(r => P.stdout!.once('data', r)); }); test.afterAll(() => { P.kill(); });
test.beforeEach(async ({ page }) => { errs.length = 0; page.on('pageerror', e => errs.push(e.message)); await page.addInitScript(port => { (window as any).__TAURI__ = { core: { invoke: async (c: string, a: any) => { const brut = a instanceof Uint8Array, r = await fetch(`http://127.0.0.1:${port}/${c}`, { method: 'POST', body: brut ? (a as any) : JSON.stringify(a ?? {}) }); if (!r.ok) throw await r.text(); return c === 'moteur' ? r.arrayBuffer() : r.json(); } } }; }, PORT); });
test.afterEach(() => { expect(errs).toEqual([]); });
const rapide = async (p: Page) => { await p.goto('/#parametres'); await p.getByRole('button', { name: 'Rapide' }).click(); await expect(p.locator('#s-inf')).toHaveText(/48000 Hz, 256 échantillons, 5,3 ms/); }, pos = (p: Page) => p.locator('.pos').innerText();
test('moteur natif : choisir, jouer le morceau de démo, régler la taille des paquets', async ({ page: p }) => {
  await rapide(p); await p.locator('#s-tr').selectOption('128'); await expect(p.locator('#s-inf')).toHaveText(/128 échantillons/); await p.goto('/#projets'); await p.getByRole('button', { name: /Morceau de démo/ }).click(); await p.waitForSelector('.clip'); await p.locator('.playb').click(); await expect.poll(() => pos(p), { timeout: 20000 }).toMatch(/^2\./);
  await p.locator('.playb').click(); await p.waitForTimeout(300); const a = await pos(p); await p.waitForTimeout(400); expect(await pos(p)).toBe(a);
});
test('moteur natif : enregistrer le micro, puis réécouter la prise', async ({ page: p }) => {
  await rapide(p); await p.goto('/#projets'); await p.getByRole('button', { name: /Poser sa voix/ }).click(); await p.waitForSelector('.tline'); await p.keyboard.press('r'); await expect(p.locator('.clip.rec, .recg, .rcl').or(p.locator('.recb.on, .rec.on, [aria-label*="rrêter l’enregistrement"]')).first()).toBeVisible({ timeout: 15000 }); await p.waitForTimeout(4500); await p.keyboard.press('r'); await expect(p.locator('.clip')).toHaveCount(1, { timeout: 15000 });
});
test('moteur natif : une carte débranchée ne laisse pas le studio muet', async ({ page: p }) => {
  await rapide(p); await p.request.post(`http://127.0.0.1:${PORT}/debranche`); await expect(p.locator('.toast')).toContainText('débranchée'); await expect(p.locator('#s-inf')).toHaveText(/48000 Hz/, { timeout: 10000 }); await p.locator('#s-out').selectOption('absente'); await expect(p.locator('.toast')).toContainText('n’est plus là'); await expect(p.locator('#s-inf')).toHaveCount(0);
  await p.goto('/#projets'); await p.getByRole('button', { name: /Morceau de démo/ }).click(); await p.waitForSelector('.clip'); await p.locator('.playb').click(); await expect.poll(() => pos(p), { timeout: 20000 }).not.toMatch(/^1\.1\.1/);
});

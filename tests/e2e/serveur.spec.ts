// Ce que voit une personne selon l'état du serveur : jamais d'adresse à saisir, jamais de détail technique.
import { expect, test, type Page } from '@playwright/test'; import fs from 'node:fs'; import os from 'node:os'; import path from 'node:path'; import { start } from '../../apps/server/src/main.mjs';
const INTERDIT = /serveur|docker|localhost|adresse du|api\b|http/i, visible = async (p: Page) => p.locator('body').innerText();
test('aucun serveur prévu : la communauté n’apparaît nulle part', async ({ page }) => {
  await page.goto('/#accueil'); await page.waitForSelector('.nv'); await page.waitForTimeout(600); await expect(page.locator('.nv')).not.toContainText('Communauté'); await page.goto('/#communaute/fil'); await expect(page).toHaveURL(/#accueil/); expect(await visible(page)).not.toMatch(INTERDIT);
  await page.keyboard.press('Control+k'); await page.locator('#palq').fill('communauté'); await expect(page.locator('#pall')).not.toContainText('Communauté'); await page.keyboard.press('Escape');
  await page.goto('/#aide'); await expect(page.locator('main')).not.toContainText('Publier et travailler à plusieurs'); await page.goto('/#projets'); await page.getByRole('button', { name: /Morceau de démo/ }).click(); await page.waitForSelector('.clip'); await page.locator('.top button[aria-haspopup]').first().click(); await expect(page.getByRole('menuitem', { name: 'Exporter le morceau' })).toBeVisible(); await expect(page.getByRole('menuitem', { name: 'Publier dans la communauté' })).toHaveCount(0); await expect(page.getByRole('menuitem', { name: 'Travailler à plusieurs' })).toHaveCount(0);
});
test('serveur en panne : un message simple, puis la communauté revient', async ({ page }) => {
  const dir = fs.mkdtempSync(path.join(os.tmpdir(), 'nl-')), S = await start({ dir, port: 8795, host: '127.0.0.1', quiet: true }), U = 'http://127.0.0.1:8795/';
  try {
    await page.goto(U + '#accueil'); await expect(page.locator('.nv')).toContainText('Communauté'); await page.route('**/api/**', r => r.abort()); await page.goto('about:blank'); await page.goto(U + '#communaute/fil'); await expect(page.locator('main')).toContainText('La communauté est momentanément indisponible'); await expect(page.locator('main input')).toHaveCount(0); expect(await visible(page)).not.toMatch(INTERDIT);
    await page.unroute('**/api/**'); await page.getByRole('button', { name: 'Réessayer' }).click(); await expect(page.locator('.con')).toBeVisible();
    // Une erreur interne arrive sans détail technique.
    await page.route('**/api/**/feed*', r => r.fulfill({ status: 500, contentType: 'text/html', body: '<pre>TypeError at db.mjs:12</pre>' })); await page.route('**/api/feed*', r => r.fulfill({ status: 500, contentType: 'text/html', body: '<pre>TypeError at db.mjs:12</pre>' })); await page.goto(U + '#communaute/explorer'); await expect(page.locator('main')).toContainText('Un problème est survenu'); expect(await page.locator('main').innerText()).not.toMatch(/TypeError|db\.mjs|500/);
  } finally { await S.close(); fs.rmSync(dir, { recursive: true, force: true }); }
});

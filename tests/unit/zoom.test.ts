import { describe, expect, test } from 'vitest';
import { fenetre, nomPas, pasAuto, traitVoisin } from '../../apps/web/src/zoom.ts';
describe('aimant selon le zoom', () => {
  test('plus on zoome, plus le pas est fin, sans jamais redevenir plus large', () => {
    let avant = Infinity; for (let z = 0.4; z <= 1600; z *= 1.1) { const g = pasAuto(z, 4); expect(g).toBeLessThanOrEqual(avant); if (z >= 6) { expect(g * z).toBeGreaterThanOrEqual(6); expect(g * z).toBeLessThan(12.01); } avant = g; }
    expect(pasAuto(28, 4)).toBe(0.25); expect(pasAuto(400, 4)).toBe(1 / 64); expect(pasAuto(1600, 4)).toBe(1 / 256); expect(pasAuto(1, 3)).toBe(3);
  });
  test('noms des pas', () => { expect([4, 1, 0.25, 1 / 64, 1 / 3].map(g => nomPas(g, 4, 'Mesure'))).toEqual(['Mesure', '1/4', '1/16', '1/256', '1/8T']); });
  test('flèches : trait voisin, même en partant d’entre deux traits', () => { expect(traitVoisin(1, 0.25, 1)).toBe(1.25); expect(traitVoisin(1, 0.25, -1)).toBe(0.75); expect(traitVoisin(1.1, 0.25, 1)).toBe(1.25); expect(traitVoisin(1.1, 0.25, -1)).toBe(1); expect(traitVoisin(0, 0.25, -1)).toBe(0); const g = 1 / 256, b = 51 * g - 0.5 / 24000; /* un demi-échantillon avant le trait */ expect(traitVoisin(b, g, 1)).toBeCloseTo(52 * g, 9); expect(traitVoisin(b, g, -1)).toBeCloseTo(50 * g, 9); });
  test('clip large : seule la partie à l’écran est dessinée', () => {
    const v = { x: 10, l: 2 }; expect(fenetre(v, 0, 3000)).toBe(''); expect(fenetre(v, 0, 1e6)).toBe('9000|14000'); expect(fenetre(v, 12500, 1e6)).toBe('0|1500'); expect(fenetre(v, 0, 9500)).toBe('9000|9500'); expect(fenetre(v, 50000, 9500)).toBe('0|0'); expect(fenetre(v, 0, 5000)).toBe('5000|5000');
  });
});

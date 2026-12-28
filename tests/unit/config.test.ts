import { expect, test } from 'vitest';
const { usable } = await import('../../apps/web/src/config.ts');
test('adresse du serveur : HTTPS ou HTTP (canal chiffré), rien d’autre', () => {
  expect(usable('https://studio.exemple.fr/')).toBe('https://studio.exemple.fr'); expect(usable('http://193.160.130.52:1506/')).toBe('http://193.160.130.52:1506'); expect(usable('http://localhost:8787')).toBe('http://localhost:8787'); expect(usable('http://192.168.1.20:8787/')).toBe('http://192.168.1.20:8787'); expect(usable('pas une adresse')).toBe(''); expect(usable('')).toBe(''); expect(usable('javascript:alert(1)')).toBe('');
});

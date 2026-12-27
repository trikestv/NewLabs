import { expect, test } from 'vitest';
const { usable } = await import('../../apps/web/src/config.ts');
test('adresse du serveur : HTTPS partout, HTTP seulement sur sa propre machine ou son réseau', () => {
  expect(usable('https://studio.exemple.fr/')).toBe('https://studio.exemple.fr'); expect(usable('http://193.160.130.52:1506')).toBe(''); expect(usable('http://localhost:8787')).toBe('http://localhost:8787'); expect(usable('http://192.168.1.20:8787/')).toBe('http://192.168.1.20:8787'); expect(usable('http://172.32.0.1')).toBe(''); expect(usable('')).toBe(''); expect(usable('javascript:alert(1)')).toBe('');
});

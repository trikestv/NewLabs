import { expect, test } from 'vitest'; import { depaquet, paquet } from '@newlabs/audio-engine';
test('paquets du moteur natif : textes accentués, tableaux décalés, vides et de tailles impaires', () => {
  const g = new Float32Array([9, 1, 2, 3]), q = [['@smp', 4, 44100, [g.subarray(1), new Float32Array(3)]], ['note_on', 1, 60, true], ['é€', new Int16Array([1, -2, 3])], ['@bank', 1, 2, 44100, new Int16Array(0)]], u = paquet(q); const n = new DataView(u.buffer).getUint32(0, true), j = JSON.parse(new TextDecoder().decode(u.subarray(4, 4 + n))), deb = Math.ceil((4 + n) / 8) * 8;
  expect(j[1]).toEqual(['note_on', 1, 60, 1]); expect(j[2][0]).toBe('é€'); expect([...new Int16Array(u.buffer, deb + j[2][1].i[0], 3)]).toEqual([1, -2, 3]); expect(j[0][3][0].f[0] % 8).toBe(0); expect([...new Float32Array(u.buffer, deb + j[0][3][0].f[0], 3)]).toEqual([1, 2, 3]); expect((depaquet(u.buffer as ArrayBuffer)[0] as any)[3][0]).toEqual(new Float32Array([1, 2, 3]));
});

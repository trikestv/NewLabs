import { expect, test } from 'vitest'; import { courts, typeDe } from '../../apps/web/src/noms.ts';
test('noms courts : le début répété part, le type et les numéros restent', () => {
  expect(courts(['PG ASTRO Accent Bell C#', 'PG ASTRO Accent Flute 01', 'PG ASTRO Accent Night Sky', 'PG ASTRO Accent Guitar Am'])).toEqual(['Bell C#', 'Flute 01', 'Night Sky', 'Guitar Am']);
  expect(courts(['Boucle 001', 'Boucle 002', 'Boucle 003'])).toEqual(['Boucle 001', 'Boucle 002', 'Boucle 003']); expect(courts(['Pack_X_Kick_1', 'Pack_X_Kick_2', 'Pack_X_Kick_3'])).toEqual(['Kick 1', 'Kick 2', 'Kick 3']);
  expect(courts(['Pack 01 C', 'Pack 02 D', 'Pack 03 Am'])).toEqual(['Pack 01 C', 'Pack 02 D', 'Pack 03 Am']); expect(courts(['Kick lourd', 'Kick sec'])).toEqual(['Kick lourd', 'Kick sec']);
  expect(courts(['A Vent doux', 'A Vent froid', 'A Vent sec', 'Autre chose', 'Pluie fine', 'Orage', 'Mer calme'])).toEqual(['A Vent doux', 'A Vent froid', 'A Vent sec', 'Autre chose', 'Pluie fine', 'Orage', 'Mer calme']); expect(courts([])).toEqual([]);
});
test('type d’un son : son nom, puis ses dossiers', () => {
  for (const [p, k] of [['Kicks/PG 01.wav', 'kick'], ['Drums/808 Kick dur.wav', 'kick'], ['PG ASTRO 808 Glide C.wav', 'bass'], ['808s/01.wav', 'bass'], ['Accents/PG ASTRO Accent Bell C.wav', 'bell'], ['Mélodies/Été.wav', 'loop'], ['x/Guitar Loop 120bpm.wav', 'loop'], ['Open Hats/oh_02.wav', 'hat'], ['HiHat01.wav', 'hat'], ['Flûte douce.wav', 'wind'], ['Violons.wav', 'strings'], ['Sons/Truc.wav', ''], ['Bass/DarkPluck.wav', 'pluck'], ['Piano/abc.v2.wav', 'keys']]) expect([p, typeDe(p)]).toEqual([p, k]);
});

// Styles de mastering et boucles : tout est original et sous licence CC0.
import type { Note } from '@newlabs/project-format';
export { FXSETS, parseChain, PRESETS, sameChain, sameSet, SUGGEST, TAGS, type FxSet, type Preset } from './presets.ts';

export const MASTERS: { id: string; name: string; en: string; lufs: number; desc: string; den: string; chain: string }[] = [
  { id: 'balance', name: 'Équilibré', en: 'Balanced', lufs: -14, desc: 'Fidèle au mix, niveau du streaming', den: 'True to the mix, streaming level', chain: 'eq_visual:t1=4,f1=28,g6=1,f6=11000;multiband:t1=-20,t2=-20,t3=-20,t4=-22,r1=1.8,r2=1.6,r3=1.6,r4=1.8;lim_clean:ceil=-1,in=0' },
  { id: 'warm', name: 'Chaud', en: 'Warm', lufs: -13, desc: 'Graves pleins, aigus doux', den: 'Full lows, soft highs', chain: 'eq_visual:t1=4,f1=26,g2=1.5,f2=110,g6=-1,f6=12000;tape:drive=30,wow=0,age=15;comp_opto:thr=-18,ratio=2,gain=1;lim_clean:ceil=-1,in=0' },
  { id: 'bright', name: 'Brillant', en: 'Bright', lufs: -13, desc: 'Air et présence', den: 'Air and presence', chain: 'eq_visual:t1=4,f1=30,g3=-1,f3=300,g5=1.2,f5=4500,g6=2.5,f6=12000;exciter:amt=12;multiband:r4=2.2;lim_clean:ceil=-1,in=0' },
  { id: 'punch', name: 'Percutant', en: 'Punchy', lufs: -11, desc: 'Batterie en avant', den: 'Drums forward', chain: 'eq_visual:t1=4,f1=30,g2=1.2,f2=80;transient:att=2.5;comp_fb:thr=-16,ratio=2,att=30,rel=90,gain=1;lim_clean:ceil=-1,in=0,rel=60' },
  { id: 'wide', name: 'Ample', en: 'Wide', lufs: -13, desc: 'Stéréo élargie, graves au centre', den: 'Wide stereo, centred lows', chain: 'eq_visual:t1=4,f1=30,g6=1.5;width:width=125,lo=130;multiband;lim_clean:ceil=-1,in=0' },
  { id: 'vintage', name: 'Vintage', en: 'Vintage', lufs: -14, desc: 'Bande et compression lente', den: 'Tape and slow compression', chain: 'tape:drive=45,wow=5,age=30,bump=2.5;comp_opto:thr=-20,ratio=2.5,gain=2;lim_vintage:ceil=-1,in=0' },
  { id: 'vocal', name: 'Voix devant', en: 'Vocal forward', lufs: -13, desc: 'Médiums clairs pour le chant et le rap', den: 'Clear mids for vocals', chain: 'eq_visual:t1=4,f1=30,g3=-1.2,f3=280,g4=1.2,f4=2200,g5=1;multiband:r1=2.5,t1=-22;lim_clean:ceil=-1,in=0' },
  { id: 'loud', name: 'Puissant', en: 'Loud', lufs: -9, desc: 'Niveau club, dynamique réduite', den: 'Club level, reduced dynamics', chain: 'eq_visual:t1=4,f1=30,g2=1;multiband:t1=-24,t2=-24,t3=-24,t4=-24,r1=3,r2=2.5,r3=2.5,r4=2.5,g1=1,g2=1,g3=1,g4=1;dist_tube@15:drive=20,tone=90;lim_clean:ceil=-0.8,in=0,rel=50' }];

export type Loop = { id: string; name: string; en: string; kind: 'drums' | 'synth'; inst: string; tag: string; bpm: number; key: number; bars: number; notes: Note[] };
const PAD: Record<string, number> = { k: 36, r: 37, s: 38, c: 39, l: 40, m: 41, t: 42, h: 43, o: 44, x: 45, d: 46, a: 47 };
/** Une ligne par son, 16 pas par mesure : X fort, x normal, - faible, 2/3 = roulement. */
const D = (s: string): Note[] => s.split(' ').flatMap(l => { const [k, p] = l.split(':'); return [...p].flatMap((c, i): Note[] => { const s = i / 4, n = PAD[k]; if (c === '.') return []; if (c === '2' || c === '3') { const q = +c; return Array.from({ length: q }, (_, j) => ({ s: s + (j * 0.25) / q, d: 0.2 / q, n, v: 0.5 + 0.12 * j })); } return [{ s, d: 0.2, n, v: c === 'X' ? 1 : c === 'x' ? 0.78 : 0.42 }]; }); });
/** "début,durée,notes+notes" en temps et demi-tons MIDI. */
const M = (s: string, v = 0.8): Note[] => s.split(' ').flatMap(x => { const [a, d, n] = x.split(','); return n.split('+').map(q => ({ s: +a, d: +d, n: +q, v })); });
export const LOOPS: Loop[] = ([
  ['Trap nocturne', 'Night trap', 'drums', 'trap', 'trap', 142, -1, 2, D('k:X.....X...x.....X.....x.X....... c:........X...............X....... h:x.x.x.x.x.x.x2x.x.x.x.x.x.3.x.2.')],
  ['Trap roulante', 'Rolling trap', 'drums', '808', 'trap', 138, -1, 2, D('k:X..x......X.....X..x..X......... s:........X...............X......- h:x.xxx.x.x.x2x.x.x.xxx.x.x.3.x2x2 o:..............x...............x.')],
  ['Drill glissante', 'Sliding drill', 'drums', 'drill', 'rap', 143, -1, 2, D('k:X......x..X.....X....x....X..... s:......X.......X.......X.......X. h:x..x..x..x..x.x.x..x..x..x2.x.x.')],
  ['Boom bap classique', 'Classic boom bap', 'drums', 'boombap', 'rap', 90, -1, 2, D('k:X......xX.x.....X.....x.X.x...x. s:....X.......X.......X.......X..- h:x.x.x.x.x.x.x.x.x.x.x.x.x.x.x.o.')],
  ['Boom bap lourd', 'Heavy boom bap', 'drums', 'boombap', 'rap', 84, -1, 1, D('k:X.x.....X.x..x.. s:....X.......X... h:x-x-x-x-x-x-x-x-')],
  ['House quatre temps', 'Four on the floor', 'drums', 'club', 'pop', 124, -1, 1, D('k:X...X...X...X... c:....X.......X... o:..x...x...x...x. h:x.-xx.-xx.-xx.-x')],
  ['Techno sèche', 'Dry techno', 'drums', 'club', 'pop', 132, -1, 1, D('k:X...X...X...X... h:..x...x...x...x. r:...x..x....x..x. d:x...x...x...x...')],
  ['Pop directe', 'Straight pop', 'drums', 'acoustic', 'pop', 112, -1, 2, D('k:X.....x.X.......X.....x.X.x..... s:....X.......X.......X.......X... h:x.x.x.x.x.x.x.x.x.x.x.x.x.x.x.x. x:X...............................')],
  ['Rock carré', 'Solid rock', 'drums', 'rock', 'rock', 126, -1, 2, D('k:X.....x.X.x.....X.....x.X.x..x.. s:....X.......X.......X.......X..x d:X.x.X.x.X.x.X.x.X.x.X.x.X.x.X.x.')],
  ['R&B feutré', 'Smooth R&B', 'drums', 'rnb', 'rnb', 76, -1, 2, D('k:X......x..x.....X......x....x... c:....X.......X.......X.......X... h:x.xxx.x-x.xxx.x-x.xxx.x-x.x2x.x- r:..........x...............x.....')],
  ['Lo-fi tranquille', 'Calm lo-fi', 'drums', 'lofi', 'lofi', 78, -1, 2, D('k:X.......x.x.....X......xx....... s:....X.......X.......X.......X... h:x.-.x.-.x.-.x.-xx.-.x.-.x.-.x.-.')],
  ['Reggaeton', 'Reggaeton', 'drums', 'club', 'pop', 95, -1, 1, D('k:X...X...X...X... s:...x..x....x..x. h:x.x.x.x.x.x.x.x.')],
  ['808 en la mineur', '808 in A minor', 'synth', 'bass808', 'trap', 142, 21, 2, M('0,1.4,33 1.5,1,33 3,0.7,36 4,1.4,29 5.5,1,29 7,0.8,31', 0.95)],
  ['808 glissée', 'Sliding 808', 'synth', 'bass808', 'rap', 143, 17, 2, M('0,1.85,29 1.75,0.85,41 2.5,1.3,29 4,1.85,32 5.75,0.85,36 6.5,1.4,27', 0.95)],
  ['Basse house', 'House bass', 'synth', 'bass_analog', 'pop', 124, 21, 1, M('0.5,0.3,45 1.5,0.3,45 2,0.2,48 2.5,0.3,45 3.5,0.3,43')],
  ['Basse funk', 'Funk bass', 'synth', 'bass_pluck', 'rnb', 104, 16, 2, M('0,0.4,40 0.75,0.2,40 1.5,0.4,43 2.25,0.2,45 2.5,0.4,46 3,0.3,47 4,0.4,40 4.75,0.2,40 5.5,0.4,50 6.5,0.3,47 7,0.3,45 7.5,0.3,43')],
  ['Accords mineurs sombres', 'Dark minor chords', 'synth', 'piano_soft', 'trap', 142, 21, 4, M('0,3.9,57+60+64 4,3.9,53+57+60 8,3.9,55+59+62 12,3.9,52+56+59', 0.65)],
  ['Accords pop', 'Pop chords', 'synth', 'piano', 'pop', 112, 0, 4, M('0,1.9,48+60+64+67 2,1.9,60+64+67 4,1.9,43+59+62+67 6,1.9,59+62+67 8,1.9,45+57+60+64 10,1.9,57+60+64 12,1.9,41+57+60+65 14,1.9,57+60+65', 0.72)],
  ['Accords lo-fi', 'Lo-fi chords', 'synth', 'epiano', 'lofi', 78, 2, 4, M('0,3.4,50+57+61+64 4,3.4,55+59+62+66 8,3.4,52+59+62+67 12,3.4,57+61+64+67', 0.62)],
  ['Accords R&B', 'R&B chords', 'synth', 'epiano', 'rnb', 76, 12, 4, M('0,2.8,48+58+62+63+67 3,0.8,46+58+62+65 4,3.6,44+55+60+63+67 8,3.6,41+56+60+63+67 12,3.6,43+53+59+62+65', 0.6)],
  ['Nappe aérienne', 'Airy pad', 'synth', 'pad_air', 'pop', 100, 9, 4, M('0,7.8,57+61+64+68 8,7.8,54+57+61+64', 0.6)],
  ['Cloches trap', 'Trap bells', 'synth', 'bell', 'trap', 142, 21, 2, M('0,0.5,76 0.75,0.5,72 1.5,0.5,69 2.5,0.5,71 3,0.5,72 4,0.5,77 4.75,0.5,72 5.5,0.5,69 6.5,0.5,68 7,0.8,71', 0.62)],
  ['Arpège verre', 'Glass arp', 'synth', 'pluck_glass', 'pop', 124, 21, 2, M('0,0.2,57 0.25,0.2,64 0.5,0.2,69 0.75,0.2,72 1,0.2,76 1.25,0.2,72 1.5,0.2,69 1.75,0.2,64 2,0.2,57 2.25,0.2,64 2.5,0.2,69 2.75,0.2,72 3,0.2,76 3.25,0.2,72 3.5,0.2,69 3.75,0.2,64 4,0.2,53 4.25,0.2,60 4.5,0.2,65 4.75,0.2,69 5,0.2,72 5.25,0.2,69 5.5,0.2,65 5.75,0.2,60 6,0.2,55 6.25,0.2,62 6.5,0.2,67 6.75,0.2,71 7,0.2,74 7.25,0.2,71 7.5,0.2,67 7.75,0.2,62', 0.6)],
  ['Guitare mélancolique', 'Melancholic guitar', 'synth', 'guitar', 'rap', 90, 16, 4, M('0,1,52 0.5,1,59 1,1,64 1.5,1,67 2,1,71 3,1,67 4,1,48 4.5,1,55 5,1,64 5.5,1,67 6,1,72 7,1,67 8,1,45 8.5,1,57 9,1,60 9.5,1,64 10,1,69 11,1,64 12,1,47 12.5,1,54 13,1,63 13.5,1,66 14,1,71 15,1,69', 0.7)],
  ['Lead flûte drill', 'Drill flute lead', 'synth', 'lead_flute', 'rap', 143, 17, 2, M('0,0.7,72 1,0.4,73 1.5,1,72 3,0.8,68 4,0.7,72 5,0.4,75 5.5,1,73 7,0.8,72', 0.7)],
  ['Cordes dramatiques', 'Dramatic strings', 'synth', 'strings_stac', 'rap', 90, 14, 2, M('0,0.4,62+65 0.5,0.4,62+65 1,0.4,62+65 1.5,0.4,65+69 2,0.4,64+67 2.5,0.4,64+67 3,0.4,62+65 3.5,0.4,61+64 4,0.4,58+62 4.5,0.4,58+62 5,0.4,58+62 5.5,0.4,62+65 6,0.4,61+64 6.5,0.4,61+64 7,0.4,57+61 7.5,0.4,57+61', 0.8)],
  ['Drill nerveuse', 'Restless drill', 'drums', 'drill', 'rap', 144, -1, 2, D('k:X....x..X..x....X.....x...X.x... s:......X.......X.......X.....X.X. h:x..x..x2.x..x.x.x..x..x..x3.x.x. r:...........x...............x....')],
  ['Rage', 'Rage', 'drums', 'trap', 'trap', 156, -1, 2, D('k:X..X..X...X..X..X..X..X...X.X... c:........X...............X....... h:x.x.x.x.x.x.x.x.x.x.x.x.x2x2x3x3 o:......x...............x.........')],
  ['Jazz aux balais', 'Brushed jazz', 'drums', 'jazz', 'lofi', 92, -1, 2, D('k:x.....-...x.....x.........x..-.. s:..-.x..-..-.x..-..-.x..-..-.x.x- d:x...x..xx...x..xx...x..xx...x..x h:....x.......x.......x.......x...')],
  ['Percussions latines', 'Latin percussion', 'drums', 'perc', 'pop', 98, -1, 2, D('k:X.....x.X.....x.X.....x.X...x... r:X..x..x...x.x...X..x..x...x.x... l:..x...x...x...x...x...x...x...xx m:...x......x........x......x..... h:x-x-x-x-x-x-x-x-x-x-x-x-x-x-x-x- o:....x.......x.......x.......x...')],
  ['Électro cassée', 'Broken electro', 'drums', 'electro', 'pop', 128, -1, 2, D('k:X.....x...X.....X..x......X..... s:....X.......X..x....X.......X... h:x.x-x.x-x.x-x.x-x.x-x.x-x.x-x2x2 l:..........x...............x...x. a:.......x...............x........')],
  ['Clavecin drill', 'Drill harpsichord', 'synth', 'harpsichord', 'rap', 144, 14, 2, M('0,0.4,62 0.5,0.4,69 1,0.4,74 1.5,0.4,73 2,0.4,74 3,0.4,69 3.5,0.4,65 4,0.4,58 4.5,0.4,65 5,0.4,74 5.5,0.4,72 6,0.4,70 7,0.4,69 7.5,0.4,64', 0.75)],
  ['Kalimba d’été', 'Summer kalimba', 'synth', 'kalimba', 'pop', 104, 7, 2, M('0,0.6,67 0.5,0.6,71 1,0.6,74 1.75,0.6,79 2.5,0.6,74 3,0.6,71 4,0.6,64 4.5,0.6,67 5,0.6,71 5.75,0.6,76 6.5,0.6,74 7,0.6,69', 0.75)],
  ['Guitare jazz lo-fi', 'Lo-fi jazz guitar', 'synth', 'guitar_jazz', 'lofi', 78, 2, 4, M('0,3,50+57+61+66 3,0.8,64 4,3,55+59+62+66 7,0.8,69 8,3,52+59+62+67 11,0.8,66 12,3,57+61+64+67 15,0.8,61', 0.55)],
  ['Cithare trap', 'Trap zither', 'synth', 'zither', 'trap', 140, 16, 2, M('0,0.8,64 0.75,0.8,67 1.5,0.8,71 2.5,0.8,69 3,0.8,67 4,0.8,64 4.75,0.8,62 5.5,0.8,59 6.5,0.8,62 7,0.8,64', 0.75)],
  ['Flûte à bec drill', 'Drill recorder', 'synth', 'recorder', 'rap', 144, 14, 2, M('0,0.9,74 1,0.4,77 1.5,0.9,76 3,0.8,73 4,0.9,74 5,0.4,70 5.5,0.9,69 7,0.8,73', 0.75)],
  ['Basse au médiator', 'Picked bass line', 'synth', 'bass_pick', 'rock', 126, 16, 2, M('0,0.45,40 0.5,0.45,40 1,0.45,40 1.5,0.45,43 2,0.45,45 2.5,0.45,45 3,0.45,43 3.5,0.45,42 4,0.45,36 4.5,0.45,36 5,0.45,36 5.5,0.45,40 6,0.45,38 6.5,0.45,38 7,0.45,42 7.5,0.45,38', 0.85)],
] as [string, string, 'drums' | 'synth', string, string, number, number, number, Note[]][]).map(([name, en, kind, inst, tag, bpm, key, bars, notes], i) => ({ id: 'l' + i, name, en, kind, inst, tag, bpm, key, bars, notes }));
/** Décalage le plus court pour amener une boucle dans la tonalité du projet (relative majeure/mineure comprise). */
export function keyShift(from: number, to: number) { if (from < 0 || to < 0) return 0; const rel = (k: number) => (k > 11 ? (k - 12 + 3) % 12 : k); let d = (rel(to) - rel(from) + 12) % 12; if (d > 6) d -= 12; return d; }

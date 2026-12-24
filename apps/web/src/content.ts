// Presets, styles de mastering et boucles : tout est original et sous licence CC0.
import { fxDef } from '@newlabs/audio-engine'; import { uid, type FxInst, type Note } from '@newlabs/project-format';
/** Écriture compacte : "effet@dosage:réglage=valeur,…;effet…" */
export function parseChain(s: string): FxInst[] { return s.split(';').map(x => x.trim()).filter(Boolean).map(x => { const [h, ps] = x.split(':'), [id, mix] = h.split('@'), d = fxDef(id); if (!d) throw new Error('effet inconnu ' + id); const p: Record<string, number> = {}; ps?.split(',').forEach(q => { const [k, v] = q.split('='); const r = d.ps.find(z => z.k === k); if (!r || !isFinite(+v) || +v < r.min || +v > r.max) throw new Error(`réglage invalide ${id}.${q}`); p[k] = +v; }); return { uid: uid(), id, on: true, mix: mix ? +mix : d.mix, sc: -1, p }; }); }
export type Preset = { name: string; en: string; tag: string; chain: string };
const V = 'denoise:red=10;gate:thr=-50';
export const PRESETS: Preset[] = ([
  ['Rap lead', 'Rap lead', 'rap', `${V};tune:speed=60,force=55;eq_visual:t1=4,f1=90,g3=-2.5,f3=350,g5=3,f5=4200,g6=2;deesser:thr=-34;comp_digital:thr=-22,ratio=4,att=4,rel=80,gain=5;one_warm:amt=25;delay_sync@8:div=8,fb=18,duck=60;rev_studio@8`],
  ['Rap agressif', 'Aggressive rap', 'rap', `${V};eq_visual:t1=4,f1=110,g4=2.5,f4=1800,g5=4,f5=5000;comp_fb:thr=-26,ratio=6,att=3,rel=70,gain=7;dist_tube@30:drive=35;deesser:thr=-32,red=12;lim_fet:in=4`],
  ['Ad-libs larges', 'Wide ad-libs', 'rap', `gate:thr=-46;tune:speed=10;phone@55:lo=350,hi=4500,drive=25;doubler:width=100,detune=14;delay_pp@25:fb=40;rev_vocal@22:decay=2.4`],
  ['Backs rap', 'Rap backing', 'rap', `gate:thr=-46;tune:speed=20;eq_visual:t1=4,f1=180,g4=-2,f4=2500;comp_digital:thr=-26,ratio=5,gain=5;widener:width=70;rev_room@16`],
  ['Drill sombre', 'Dark drill', 'rap', `${V};tune:speed=25,force=80;formant:form=-2;eq_visual:t1=4,f1=80,g2=2,f2=180,g5=2;comp_opto:gain=5;delay_filter@16:div=7,fb=45;rev_vocal@14:damp=70`],
  ['Trap mélodique', 'Melodic trap', 'trap', `${V};tune:speed=0,force=100;eq_visual:t1=4,f1=120,g3=-3,f3=300,g6=4,f6=11000;deesser:thr=-35;comp_digital:thr=-24,ratio=4,gain=6;one_shine:amt=35;delay_pp@20:fb=38,duck=45;rev_vocal@24:decay=3`],
  ['Voix robot trap', 'Trap robot voice', 'trap', `gate:thr=-46;tune:speed=0,mode=1;chorus@25;comp_digital:thr=-24,ratio=5,gain=6;delay_sync@20:div=7;rev_shimmer@18`],
  ['808 qui tape', 'Hard 808', 'trap', `dist_tube@45:drive=40,tone=45;eq3:low=3,mid=-2;comp_digital:thr=-14,ratio=4,att=20,gain=3;lim_clean:in=3`],
  ['Batterie trap', 'Trap drums', 'trap', `transient:att=5,sus=-2;eq_visual:g1=0,t2=2,g2=2.5,f2=70,g6=3,f6=9000;comp_fb@60:thr=-20,ratio=4,att=15;lim_clean:in=3`],
  ['Mélodie lointaine', 'Distant melody', 'trap', `multifilter:freq=3200,res=8;tape:wow=35,age=50;delay_filter@30:div=5;rev_hybrid@35:decay=3.5`],
  ['Chant pop brillant', 'Bright pop vocal', 'pop', `${V};tune:speed=45,force=70;eq_visual:t1=4,f1=100,g3=-2,f3=280,g5=2.5,f5=3500,g6=4,f6=12000;deesser:thr=-34;comp_opto:thr=-24,gain=5;exciter:amt=20;delay_sync@10:div=5,duck=60;rev_studio@16`],
  ['Pop intime', 'Intimate pop', 'pop', `denoise:red=12;tune:speed=120,force=50;vocal:pres=30,air=55,comp=55;deesser;rev_room@12:decay=0.6`],
  ['Chœurs pop', 'Pop choir', 'pop', `tune:speed=30;harmony:i1=2,i2=4,l1=-5,l2=-7;eq_visual:t1=4,f1=200;widener:width=80;rev_vocal@30:decay=2.6`],
  ['Synthé pop large', 'Wide pop synth', 'pop', `eq_simple:lc=120,air=3;ensemble@45;pump:depth=45;rev_studio@18`],
  ['Piano pop', 'Pop piano', 'pop', `eq_visual:t1=4,f1=90,g3=-2,f3=350,g5=2.5;comp_opto@60:gain=3;rev_studio@16`],
  ['R&B soyeux', 'Silky R&B', 'rnb', `${V};tune:speed=70,force=65;eq_visual:t1=4,f1=90,g2=1.5,f2=200,g6=4,f6=12000;comp_opto:thr=-26,ratio=3,gain=5;tape@50:drive=25;delay_sync@14:div=5,fb=30,duck=50;rev_vocal@22:decay=2.8`],
  ['R&B empilé', 'Stacked R&B', 'rnb', `tune:speed=25;harmony:i1=2,i2=-3,l1=-4,l2=-6;comp_digital:gain=4;chorus@20;rev_studio@28:decay=2.2`],
  ['Rhodes doux', 'Soft keys', 'rnb', `tape:drive=30,wow=18;tremolo:rate=3.2,depth=25,phase=180;eq3:high=-2;rev_room@18`],
  ['Rock lead', 'Rock lead vocal', 'rock', `gate:thr=-44;eq_visual:t1=4,f1=110,g4=3,f4=2200;comp_fb:thr=-24,ratio=6,att=3,gain=6;dist_blues@20:drive=30;delay_sync@10:div=5;rev_studio@14`],
  ['Cri saturé', 'Distorted scream', 'rock', `gate:thr=-40;comp_digital:thr=-26,ratio=8,gain=6;dist_classic@50:drive=45;eq_visual:t1=4,f1=140,g5=-2;rev_room@14`],
  ['Batterie rock', 'Rock drums', 'rock', `transient:att=4,sus=3;comp_fb@50:thr=-24,ratio=6,att=12,gain=5;eq3:low=2,high=2;rev_room@14:size=65,decay=1`],
  ['Voix lo-fi', 'Lo-fi vocal', 'lofi', `lofi:rate=14000,wow=40;eq_visual:t1=4,f1=200,t6=5,f6=6000;comp_opto:gain=4;tape:age=60;rev_spring@18`],
  ['Beat poussiéreux', 'Dusty beat', 'lofi', `lofi:bits=11,rate=20000,tone=7000;tape:drive=45,age=45,hiss=20;comp_fb@60:thr=-22,ratio=4,att=20,gain=4`],
  ['Piano cassette', 'Cassette piano', 'lofi', `tape:wow=55,age=65,drive=35;multifilter:freq=4500,res=5;vibrato:rate=0.6,depth=12;rev_room@20`],
  ['Vinyle nocturne', 'Night vinyl', 'lofi', `eq_simple:lc=60,tilt=-3;bitcrusher@35:bits=10,rate=22000;tape:wow=30,hiss=35;rev_spring@14`],
  ['Guitare claire', 'Clean guitar', 'guitar', `comp_pedal@60:thr=-26,ratio=4;amp:model=0,drive=20,treb=58;chorus@25;rev_spring@18`],
  ['Guitare crunch', 'Crunch guitar', 'guitar', `gate:thr=-52;amp:model=1,drive=45,mid=60;rev_room@12`],
  ['Guitare lead', 'Lead guitar', 'guitar', `gate:thr=-50;dist_blues:drive=30;amp:model=2,drive=55,mid=62;delay_sync@20:div=5,fb=32;rev_studio@14`],
  ['Guitare métal', 'Metal guitar', 'guitar', `gate:thr=-44,rel=60;amp_pro:model=3,drive=65,bass=58,mid=40,treb=60,sag=10;eq_visual:t1=4,f1=80,t6=5,f6=9500;lim_clean:in=2`],
  ['Guitare ambiante', 'Ambient guitar', 'guitar', `amp:model=0,drive=15;phaser@35:rate=0.2;delay_pp@35:div=4,fb=55;rev_shimmer@40`],
  ['Fuzz psyché', 'Psychedelic fuzz', 'guitar', `fuzz_vintage:drive=60;cab:cab=1;flanger@35;rev_spring@20`],
  ['Funk wah', 'Funk wah', 'guitar', `comp_pedal:thr=-28;autowah:depth=70;amp:model=0,drive=25;rev_room@10`],
  ['Basse ronde', 'Round bass', 'bass', `comp_opto:thr=-24,ratio=4,gain=4;amp:model=4,drive=25,bass=60,cab=4;eq3:high=-2`],
  ['Basse slap', 'Slap bass', 'bass', `comp_digital:thr=-22,ratio=5,att=8,gain=4;eq_visual:g2=3,f2=80,g3=-3,f3=500,g5=4,f5=3200;transient:att=3`],
  ['Basse saturée', 'Driven bass', 'bass', `octaver:o1=20,o2=0,dry=100;dist_tube@50:drive=50;amp:model=4,cab=4;lim_clean:in=3`],
  ['Sub propre', 'Clean sub', 'bass', `eq_visual:t1=4,f1=28,t6=5,f6=2500;comp_digital:thr=-18,ratio=3,gain=2;width:width=0`],
  ['Podcast', 'Podcast', 'podcast', `denoise:red=16;gate:thr=-52,red=25,rel=250;eq_visual:t1=4,f1=75,g2=1.5,f2=140,g3=-2.5,f3=320,g5=2.5,f5=3800;deesser:thr=-34;one_level:amt=55;lim_clean:ceil=-1.5,in=2`],
  ['Podcast radio', 'Radio voice', 'podcast', `denoise:red=14;eq_visual:t1=4,f1=70,g2=3,f2=120,g5=3,f5=4200;comp_digital:thr=-26,ratio=5,gain=7;exciter:amt=15;lim_clean:in=3`],
  ['Interview distante', 'Remote interview', 'podcast', `denoise:red=24,sens=65;eq_visual:t1=4,f1=110,g3=-3,f3=450,g5=3;one_level:amt=70;deesser`],
  ['Voix téléphone', 'Phone voice', 'fx', `phone:drive=45,noise=25;comp_digital:thr=-24,ratio=6,gain=4`],
  ['Voix du démon', 'Demon voice', 'fx', `formant:form=-6,pitch=-7;multipitch:s1=-12,l1=-6,p1=0,s2=-5,l2=-12,p2=0;dist_tube@25;rev_hybrid@25`],
  ['Voix écureuil', 'Chipmunk voice', 'fx', `pitch:semi=9,form=5;comp_digital:gain=3`],
  ['Onde rythmée', 'Rhythmic wave', 'fx', `gater:div=10,smooth=4;autofilter:sync=1,depth=70;delay_pp@25;rev_studio@20`],
  ['Rêve inversé', 'Reverse dream', 'fx', `reverse:div=1,fade=40;delay_filter@30:fb=55;rev_shimmer@45:decay=7`],
] as [string, string, string, string][]).map(([name, en, tag, chain]) => ({ name, en, tag, chain }));
export const TAGS: [string, string, string][] = [['rap', 'Rap', 'Rap'], ['trap', 'Trap', 'Trap'], ['pop', 'Pop', 'Pop'], ['rnb', 'R&B', 'R&B'], ['rock', 'Rock', 'Rock'], ['lofi', 'Lo-fi', 'Lo-fi'], ['guitar', 'Guitare', 'Guitar'], ['bass', 'Basse', 'Bass'], ['podcast', 'Podcast', 'Podcast'], ['fx', 'Effets', 'FX']];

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
  ['Drill glissante', 'Sliding drill', 'drums', 'trap', 'rap', 143, -1, 2, D('k:X......x..X.....X....x....X..... s:......X.......X.......X.......X. h:x..x..x..x..x.x.x..x..x..x2.x.x.')],
  ['Boom bap classique', 'Classic boom bap', 'drums', 'boombap', 'rap', 90, -1, 2, D('k:X......xX.x.....X.....x.X.x...x. s:....X.......X.......X.......X..- h:x.x.x.x.x.x.x.x.x.x.x.x.x.x.x.o.')],
  ['Boom bap lourd', 'Heavy boom bap', 'drums', 'boombap', 'rap', 84, -1, 1, D('k:X.x.....X.x..x.. s:....X.......X... h:x-x-x-x-x-x-x-x-')],
  ['House quatre temps', 'Four on the floor', 'drums', 'club', 'pop', 124, -1, 1, D('k:X...X...X...X... c:....X.......X... o:..x...x...x...x. h:x.-xx.-xx.-xx.-x')],
  ['Techno sèche', 'Dry techno', 'drums', 'club', 'pop', 132, -1, 1, D('k:X...X...X...X... h:..x...x...x...x. r:...x..x....x..x. d:x...x...x...x...')],
  ['Pop directe', 'Straight pop', 'drums', 'acoustic', 'pop', 112, -1, 2, D('k:X.....x.X.......X.....x.X.x..... s:....X.......X.......X.......X... h:x.x.x.x.x.x.x.x.x.x.x.x.x.x.x.x. x:X...............................')],
  ['Rock carré', 'Solid rock', 'drums', 'acoustic', 'rock', 126, -1, 2, D('k:X.....x.X.x.....X.....x.X.x..x.. s:....X.......X.......X.......X..x d:X.x.X.x.X.x.X.x.X.x.X.x.X.x.X.x.')],
  ['R&B feutré', 'Smooth R&B', 'drums', '808', 'rnb', 76, -1, 2, D('k:X......x..x.....X......x....x... c:....X.......X.......X.......X... h:x.xxx.x-x.xxx.x-x.xxx.x-x.x2x.x- r:..........x...............x.....')],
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
] as [string, string, 'drums' | 'synth', string, string, number, number, number, Note[]][]).map(([name, en, kind, inst, tag, bpm, key, bars, notes], i) => ({ id: 'l' + i, name, en, kind, inst, tag, bpm, key, bars, notes }));
/** Décalage le plus court pour amener une boucle dans la tonalité du projet (relative majeure/mineure comprise). */
export function keyShift(from: number, to: number) { if (from < 0 || to < 0) return 0; const rel = (k: number) => (k > 11 ? (k - 12 + 3) % 12 : k); let d = (rel(to) - rel(from) + 12) % 12; if (d > 6) d -= 12; return d; }

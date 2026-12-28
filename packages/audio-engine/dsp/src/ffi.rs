//! Interface C appelée par l'AudioWorklet et le rendu hors ligne.
use crate::{analysis, engine::*, fx, inst::*, dsp::*, pitch::Detector}; use std::rc::Rc;
/// Tout l'état d'un moteur. Un par fil : dans l'application Windows, la lecture et l'export tournent chacun sur le leur sans se gêner. En WebAssembly il n'y a qu'un fil, donc un seul moteur, comme avant.
struct Etat { e: Option<Engine>, res: Vec<f32>, txt: Vec<u8>, buf: Vec<f64>, net: Option<crate::chords::Nets>, song: Option<crate::chords::Song>, scn: Option<crate::separe::Scn>, passe: Option<crate::separe::Passe> }
thread_local! { static G: std::cell::UnsafeCell<Etat> = const { std::cell::UnsafeCell::new(Etat { e: None, res: Vec::new(), txt: Vec::new(), buf: Vec::new(), net: None, song: None, scn: None, passe: None }) }; }
// Chaque fonction ci-dessous est appelée seule, jamais depuis une autre pendant qu'elle tient l'état.
fn g() -> &'static mut Etat { G.with(|c| unsafe { &mut *c.get() }) }
pub fn e() -> &'static mut Engine { g().e.get_or_insert_with(|| Engine::new(48000.0)) }
fn res(v: Vec<f32>) -> usize { let n = v.len(); g().res = v; n } fn txt(v: Vec<u8>) -> usize { g().txt = v; g().txt.len() } fn buf() -> &'static mut Vec<f64> { &mut g().buf }
/// Nombres posés par la page dans le tampon de texte.
fn recu(t: &[u8]) -> Vec<f32> { t.chunks_exact(4).map(|b| f32::from_le_bytes([b[0], b[1], b[2], b[3]])).collect() }
/// Libère le moteur de ce fil.
pub fn oublie() { let e = g().e.take(); drop(e); }
/// Résultats lus directement par l'application Windows, sans passer par un pointeur.
pub fn floats() -> &'static [f32] { &g().res } pub fn tampon(v: &[f64]) { let b = buf(); b.clear(); b.extend_from_slice(v); }
/// Un nombre venu de la page, converti comme le fait WebAssembly : -1 devient la plus grande valeur d'un entier sans signe.
trait De { fn de(v: f64) -> Self; } impl De for f64 { fn de(v: f64) -> Self { v } } impl De for f32 { fn de(v: f64) -> Self { v as f32 } } impl De for i32 { fn de(v: f64) -> Self { v as i64 as i32 } } impl De for u32 { fn de(v: f64) -> Self { v as i64 as u32 } } impl De for usize { fn de(v: f64) -> Self { v as i64 as u32 as usize } }
trait Vers { fn vers(self) -> f64; } impl Vers for () { fn vers(self) -> f64 { 0.0 } } impl Vers for f64 { fn vers(self) -> f64 { self } } impl Vers for f32 { fn vers(self) -> f64 { self as f64 } } impl Vers for i32 { fn vers(self) -> f64 { self as f64 } } impl Vers for u32 { fn vers(self) -> f64 { self as f64 } } impl Vers for usize { fn vers(self) -> f64 { self as f64 } } impl<T> Vers for *const T { fn vers(self) -> f64 { 0.0 } } impl<T> Vers for *mut T { fn vers(self) -> f64 { 0.0 } }
/// Déclare les fonctions exportées, et `appelle` qui les trouve par leur nom pour l'application Windows. Les noms ne sortent tels quels qu'en WebAssembly : ailleurs, `init` ou `stop` pourraient heurter ceux du système.
macro_rules! api { ($($n:ident($($a:ident: $t:ty),*) $(-> $r:ty)? $b:block)*) => { $(#[cfg_attr(target_arch = "wasm32", no_mangle)] pub extern "C" fn $n($($a: $t),*) $(-> $r)? $b)*
    pub fn appelle(nom: &str, a: &[f64]) -> Option<f64> { #[allow(unused_mut, unused_variables)] match nom { $(stringify!($n) => { let mut i = a.iter(); Some(Vers::vers($n($(<$t as De>::de({ let $a = i.next().copied().unwrap_or(0.0); $a })),*))) })* _ => None } } }; }
api! {
init(sr: f32) { g().e = Some(Engine::new(sr)); }
res_ptr() -> *const f32 { g().res.as_ptr() }
txt_ptr() -> *const u8 { g().txt.as_ptr() }
buf_ptr(n: usize) -> *mut f64 { let b = buf(); if b.len() < n { b.resize(n, 0.0); } b.as_mut_ptr() }
in_ptr(c: usize) -> *mut f32 { e().input[c].as_mut_ptr() } out_ptr(c: usize) -> *const f32 { e().out[c].as_ptr() } process() { e().process() }
fx_catalog() -> usize { txt(fx::catalog_json().into_bytes()) } inst_catalog() -> usize { txt(inst_json().into_bytes()) }
// Transport
play(ci: f64) { e().play(ci) } stop() { e().stop() } seek(b: f64) { e().seek(b) } set_bpm(b: f64) { e().set_bpm(b) } set_sig(n: u32) { e().sig = n.max(1) }
set_loop(on: u32, a: f64, b: f64) { let k = e(); k.loop_on = on > 0; k.ls = a; k.le = b } set_repos(on: u32) { e().repos = on > 0 } endormies() -> usize { e().endormies() } set_metro(on: u32, v: f32) { let k = e(); k.metro = on > 0; k.metro_vol = v }
beat() -> f64 { e().beat() } rolling() -> u32 { let k = e(); (k.playing && k.countin <= 0.0) as u32 } counting() -> f64 { let k = e(); (k.countin / k.spb()).max(0.0) } wraps() -> u32 { e().wrapped } latency() -> u32 { e().latency() as u32 } snap() { e().snap() }
// Échantillons
sample_new(id: usize, ch: usize, n: usize, sr: f32) { let k = e(); if k.smp.len() <= id { k.smp.resize_with(id + 1, || None); } k.smp[id] = Some(Rc::new(Sample { ch: vec![vec![0.0; n]; ch], sr })); }
sample_ptr(id: usize, c: usize) -> *const f32 { match e().smp.get(id).and_then(|s| s.as_ref()) { Some(s) if c < s.ch.len() => s.ch[c].as_ptr(), _ => std::ptr::null() } }
sample_len(id: usize) -> usize { e().smp.get(id).and_then(|s| s.as_ref()).map_or(0, |s| s.len()) } sample_ch(id: usize) -> usize { e().smp.get(id).and_then(|s| s.as_ref()).map_or(0, |s| s.ch.len()) } sample_free(id: usize) { if let Some(s) = e().smp.get_mut(id) { *s = None; } }
// Pistes
track_add(id: i32, k: u32) { let e = e(); e.add_track(id, k == 1); if k == 2 { if let Some(t) = e.track(id) { t.direct = true; } } } track_lat(id: i32) -> u32 { let e = e(); e.track(id).map_or(0, |t| t.retard() as u32) } track_del(id: i32) { if id != 0 { e().tracks.retain(|t| t.id != id) } }
track_mix(id: i32, g: f32, pan: f32, mute: u32, solo: u32, mon: u32, ab: u32) { if let Some(t) = e().track(id) { t.gain = g; t.pan = pan; t.mute = mute > 0; t.solo = solo > 0; t.monitor = mon > 0; t.ab = ab > 0; } }
sends_clear(id: i32) { if let Some(t) = e().track(id) { t.sends.clear() } } send_add(id: i32, bus: i32, g: f32) { if let Some(t) = e().track(id) { t.sends.push((bus, g)) } }
clips_clear(id: i32) { if let Some(t) = e().track(id) { t.clips.clear() } }
clip_add(id: i32, smp: usize, start: f64, off: f64, dur: f64, gain: f32, fin: f32, fout: f32, rate: f64, rev: u32, ein: f32, eout: f32) { if let Some(t) = e().track(id) { t.clips.push(Clip { smp, start, off, dur, gain, fin, fout, ein, eout, rate, rev: rev > 0 }) } }
freeze(id: i32, smp: i32, start: f64, dur: f64) { if let Some(t) = e().track(id) { t.frozen = if smp < 0 { None } else { Some(Clip { smp: smp as usize, start, off: 0.0, dur, gain: 1.0, fin: 0.0, fout: 0.0, ein: 1.0, eout: 1.0, rate: 1.0, rev: false }) } } }
// Notes lues dans le tampon partagé : 4 valeurs par note (début, fin, hauteur, vélocité), triées.
notes_set(id: i32, n: usize) { let b = buf(); if let Some(t) = e().track(id) { t.notes = b[..n * 4].chunks(4).map(|c| Note { s: c[0], e: c[1], n: c[2] as u8, v: c[3] as f32 }).collect(); } }
auto_clear(id: i32) { if let Some(t) = e().track(id) { t.autos.clear() } }
auto_add(id: i32, slot: i32, p: usize, n: usize) { let b = buf(); if let Some(t) = e().track(id) { t.autos.push(Auto { slot, p, pts: b[..n * 2].chunks(2).map(|c| (c[0], c[1] as f32)).collect() }) } }
// Instruments : 0 aucun, 1 synthé, 2 batterie, 3 sampler
inst_set(id: i32, k: u32, i: usize) { if let Some(t) = e().track(id) { t.inst = match k { 1 => { let mut s = Synth::new(); s.load(i); Inst::Synth(s) } 2 => { let mut d = Drums::new(); d.load(i); Inst::Drums(d) } 3 => Inst::Sampler(Sampler::new()), _ => Inst::None } } }
inst_param(id: i32, i: usize, v: f32) { if let Some(t) = e().track(id) { match &mut t.inst { Inst::Synth(s) if i < 27 => s.p[i] = v, Inst::Sampler(s) if i < 6 => s.p[i] = v, Inst::Drums(d) if i < 48 => d.pp[i / 4][i % 4] = v, _ => {} } } }
drum_pad(id: i32, pad: usize, smp: usize) { let s = e().smp.get(smp).cloned().flatten(); if let Some(t) = e().track(id) { if let Inst::Drums(q) = &mut t.inst { if pad < 12 { q.own[pad] = s; } } } }
sampler_set(id: i32, smp: usize, n: usize) { let s = e().smp.get(smp).cloned().flatten(); let b = buf(); if let Some(t) = e().track(id) { if let Inst::Sampler(q) = &mut t.inst { q.smp = s; q.sl = b[..n * 2].chunks(2).map(|c| (c[0], c[1])).collect(); } } }
// Banques de sons réels : données 16 bits entrelacées, puis 12 valeurs par zone (début, fin, note, plage, vélocités, alternance, boucle, relâchement, gain)
bank_new(id: usize, frames: usize, ch: usize, sr: f32) -> *mut i16 { let k = e(); if k.banks.len() <= id { k.banks.resize_with(id + 1, || None); } let n = frames * ch; let mut d: Vec<i16> = Vec::with_capacity(n); // remplie par morceaux juste après : inutile de la mettre à zéro dans le fil audio
    unsafe { d.set_len(n) }; let mut b = Bank { d, ch, sr }; let p = b.d.as_mut_ptr(); k.banks[id] = Some(Rc::new(b)); p }
zones_set(id: i32, bank: usize, n: usize) { let bk = e().banks.get(bank).cloned().flatten(); let bk = match bk { Some(b) => b, None => return }; let sr = bk.sr as f64; let z: Vec<Zone> = buf()[..n * 12].chunks(12).map(|c| Zone { a: c[0] * sr, b: c[1] * sr, root: c[2] as f32, lo: c[3] as u8, hi: c[4] as u8, v0: c[5] as f32, v1: c[6] as f32, rr: c[7] as u8, ls: c[8] * sr, le: c[9] * sr, rel: c[10] > 0.5, g: c[11] as f32, lc: 0.0 }).collect(); if let Some(t) = e().track(id) { match &mut t.inst { Inst::Synth(s) => s.set_bank(bk, z), Inst::Drums(d) => { d.bank = Some(bk); d.zones = z; } _ => {} } } }
pedal(id: i32, on: u32) { if let Some(t) = e().track(id) { if let Inst::Synth(s) = &mut t.inst { s.pedal(on > 0) } } }
note_on(id: i32, n: u32, v: f32) { let k = e(); let sr = k.sr; if let Some(t) = k.track(id) { t.inst.on(n as u8, v, sr) } } note_off(id: i32, n: u32) { if let Some(t) = e().track(id) { t.inst.off(n as u8) } } panic_all() { for t in e().tracks.iter_mut() { t.inst.kill() } }
// Effets
fx_insert(id: i32, at: usize, ty: usize) { let k = e(); let sr = k.sr; if ty < fx::catalog().len() { if let Some(t) = k.track(id) { let at = at.min(t.slots.len()); let mut s = fx::Slot::new(ty, sr); if t.direct { s.direct(); } t.slots.insert(at, s); } } }
fx_remove(id: i32, at: usize) { if let Some(t) = e().track(id) { if at < t.slots.len() { t.slots.remove(at); } } } fx_move(id: i32, a: usize, b: usize) { if let Some(t) = e().track(id) { if a < t.slots.len() && b < t.slots.len() { let s = t.slots.remove(a); t.slots.insert(b, s); } } }
fx_param(id: i32, at: usize, p: usize, v: f32) { if let Some(s) = e().track(id).and_then(|t| t.slots.get_mut(at)) { s.set(p, v) } } fx_state(id: i32, at: usize, on: u32, mix: f32, sc: i32) { if let Some(s) = e().track(id).and_then(|t| t.slots.get_mut(at)) { s.on = on > 0; s.mix = mix * 0.01; s.sc = sc; } }
// Mesures
focus(id: i32, slot: i32) { e().focus = (id, slot) }
// [id, crêteG, crêteD]… puis master : LUFS M, S, I, true peak, sonde a/b, entrée G/D, accordeur Hz, confiance
meters() -> usize { let k = e(); let mut v = Vec::with_capacity(k.tracks.len() * 3 + 12); for t in k.tracks.iter_mut() { v.push(t.id as f32); v.push(t.pk[0]); v.push(t.pk[1]); t.pk = [0.0; 2]; } v.extend([k.lufs.m, k.lufs.s, k.lufs.integ, to_db(k.lufs.tp), k.probe[0], k.probe[1], k.inpk[0], k.inpk[1]]); k.inpk = [0.0; 2]; k.probe = [0.0; 2]; let (f, c) = k.tuner.as_ref().map_or((0.0, 0.0), |t| (t.f0, if t.level > 0.0008 { t.conf } else { 0.0 })); v.push(f); v.push(c); res(v) }
spectrum() -> usize { let v = e().spectrum(); res(v) } lufs_reset() { e().lufs.reset() } lufs_int() -> f32 { e().lufs.gated() } true_peak() -> f32 { to_db(e().lufs.tp) }
tuner(on: u32) { let k = e(); k.tuner = if on > 0 { Some(Detector::new(k.sr)) } else { None } }
preview(smp: i32, dur: f64, g: f32) { e().prev = if smp < 0 { None } else { Some((Clip { smp: smp as usize, start: 0.0, off: 0.0, dur, gain: g, fin: 0.0, fout: 0.01, ein: 1.0, eout: 1.0, rate: 1.0, rev: false }, 0.0)) } }
calib_start() { let k = e(); k.calib = Calib { on: true, t: 0, rec: Vec::with_capacity((k.sr * 3.1) as usize) } } calib_done() -> u32 { let k = e(); (!k.calib.on && k.calib.t > 0) as u32 }
// Retard entrée/sortie en échantillons, ou -1 si les clics n'ont pas été captés.
calib_result() -> f32 { let k = e(); let gap = (k.sr * 0.5) as usize; let r = &k.calib.rec; if r.len() < gap * 5 { return -1.0; } let mut avg = vec![0f32; gap]; for c in 1..5 { for i in 0..gap { if let Some(v) = r.get(c * gap + i) { avg[i] += v * 0.25; } } } let tpl: Vec<f32> = (0..96).map(|k| (std::f32::consts::PI * k as f32 / 8.0).sin() * (1.0 - k as f32 / 96.0)).collect(); let (mut b, mut bi, mut s) = (0.0, 0, 0.0); for i in 0..gap - 96 { let c: f32 = (0..96).map(|j| tpl[j] * avg[i + j]).sum::<f32>().abs(); s += c; if c > b { b = c; bi = i; } } if b < 8.0 * s / gap as f32 || b < 1e-3 { -1.0 } else { bi as f32 } }
// Analyse
an_bpm(id: usize) -> f32 { smp(id).map_or(0.0, |s| analysis::bpm(&s)) } an_key(id: usize) -> i32 { smp(id).map_or(-1, |s| analysis::key(&s)) } an_note(id: usize) -> f32 { smp(id).map_or(-1.0, |s| analysis::note(&s)) } an_slices(id: usize, sens: f32, max: usize) -> usize { res(smp(id).map_or(vec![], |s| analysis::slices(&s, sens, max))) }
an_loud(id: usize) -> f32 { smp(id).map_or(-70.0, |s| { let mut l = analysis::Lufs::new(s.sr); l.run(&s.ch[0], s.ch.get(1).unwrap_or(&s.ch[0])); l.gated() }) }
an_stretch(id: usize, dst: usize, ratio: f32, semi: f32) { if let Some(s) = smp(id) { let o = analysis::stretch(&s, ratio, semi); let k = e(); if k.smp.len() <= dst { k.smp.resize_with(dst + 1, || None); } k.smp[dst] = Some(Rc::new(o)); } } an_flac(id: usize, bits: u32) -> usize { txt(smp(id).map_or(vec![], |s| analysis::flac(&s, bits))) }
// Accords : charger les poids, préparer le morceau, avancer par fenêtres, lire le résultat.
// Séparation : `sep_ouvre` lit une fenêtre (gauche puis droite) dans le tampon de texte, `sep_avance` la fait progresser d'une étape et rend, à la dernière, la taille des 4 pistes en 16 bits à demi-niveau.
sep_load() -> u32 { let g = g(); g.scn = crate::separe::Scn::new(&g.txt); g.txt = Vec::new(); g.scn.is_some() as u32 }
sep_ouvre() -> u32 { let g = g(); let x = recu(&g.txt); g.txt = Vec::new(); let n = crate::separe::FEN; g.passe = match &g.scn { Some(s) if x.len() == 2 * n => Some(s.ouvre(&x[..n], &x[n..])), _ => None }; g.passe.is_some() as u32 }
sep_avance() -> usize { let g = g(); let y = match (&g.scn, &mut g.passe) { (Some(s), Some(p)) => s.avance(p), _ => None }; match y { Some(y) => { g.passe = None; txt(y.iter().flat_map(|v| ((v * 16384.0).round() as i16).to_le_bytes()).collect()) } None => 0 } }
ch_ptr(n: usize) -> *mut u8 { let g = g(); g.txt = vec![0; n]; g.txt.as_mut_ptr() }
ch_load() -> u32 { let g = g(); g.net = crate::chords::Nets::new(&g.txt); g.txt = Vec::new(); g.net.is_some() as u32 }
// L'écoute se découpe en passages indépendants : `ch_feat` donne ce qu'un réseau doit écouter, `ch_calc` calcule sa réponse (sur n'importe quel fil), `ch_put` la range.
ch_begin(id: usize) -> u32 { let ex = g().net.as_ref().map_or(0, |n| n.seconds()); let s = smp(id).map(|s| crate::chords::Song::new(&s, ex)); g().song = s; g().song.as_ref().map_or(0, |s| s.tours() as u32) }
ch_net(i: usize) -> u32 { g().song.as_ref().map_or(0, |s| s.feat(i).0 as u32) } ch_feat(i: usize) -> usize { match &g().song { Some(s) => res(s.feat(i).1), _ => 0 } }
ch_calc(k: usize) -> usize { let g = g(); let x = recu(&g.txt); match &g.net { Some(n) => res(n.run(k, &x)), _ => 0 } }
ch_put(i: usize) { let g = g(); let y = recu(&g.txt); if let Some(s) = &mut g.song { s.put(i, &y); } }
ch_read(lv: u32, stay: f32) -> usize { match &g().song { Some(s) => txt(s.read(lv, stay).into_bytes()), _ => 0 } }
// Remplace les temps trouvés par ceux du morceau complet (utile pour une piste séparée, qui n'a pas de batterie).
ch_beats(n: usize, bpm: f32) { let b: Vec<f32> = buf()[..n].iter().map(|v| *v as f32).collect(); if let Some(s) = &mut g().song { s.beats = b; s.bpm = bpm; } }
// Tempo puis temps d'un son : [bpm, t0, t1…] en secondes.
ch_tempo(id: usize) -> usize { match smp(id) { Some(s) => { let b = analysis::bpm(&s); let mut v = vec![b]; v.extend(crate::chords::beats(&s, b)); res(v) } None => 0 } }
}
fn smp(id: usize) -> Option<Rc<Sample>> { e().smp.get(id).cloned().flatten() }

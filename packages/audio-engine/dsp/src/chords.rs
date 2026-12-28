//! Accords, basse et temps d'un morceau. Deux réseaux l'écoutent, chacun à sa manière : BTC (ici) et celui de `reseau.rs`, tous deux sous licence MIT, voir LICENSES.md.
//! Leurs avis sont réunis demi-temps par demi-temps : aucun service, aucun module externe.
use crate::{analysis, dsp::*, inst::Sample, reseau::{Lvc, FEN, RAIES, SORT}}; use std::f32::consts::{PI, TAU};
const T: usize = 108; const H: usize = 128; const NB: usize = 144; const NC: usize = 170; const SR: f32 = 22050.0; const HOP: usize = 2048;
/// Durée d'une image en secondes.
pub const DT: f32 = HOP as f32 / SR;

fn half(h: u16) -> f32 { let (s, e, m) = ((h >> 15) as u32, (h >> 10 & 31) as i32, (h & 1023) as f32); let v = if e == 0 { m / 1024.0 * (-14f32).exp2() } else { (1.0 + m / 1024.0) * ((e - 15) as f32).exp2() }; if s == 1 { -v } else { v } }
/// c += a·b (a : n×k, b : k×m), écrit pour que le compilateur vectorise.
fn mul(c: &mut [f32], a: &[f32], b: &[f32], n: usize, k: usize, m: usize) { for i in 0..n { let o = &mut c[i * m..(i + 1) * m]; for j in 0..k { let v = a[i * k + j]; if v == 0.0 { continue; } for (x, y) in o.iter_mut().zip(&b[j * m..(j + 1) * m]) { *x += v * y; } } } }
/// Matrice rangée pour `mul` : `w` est donnée sortie×entrée, on la garde entrée×sortie.
fn turn(w: &[f32], o: usize, i: usize) -> Vec<f32> { let mut t = vec![0.0; o * i]; for a in 0..o { for b in 0..i { t[b * o + a] = w[a * i + b]; } } t }
struct Norm { g: Vec<f32>, b: Vec<f32> }
impl Norm { fn run(&self, x: &[f32]) -> Vec<f32> { let mut y = x.to_vec(); for r in y.chunks_mut(H) { let m = r.iter().sum::<f32>() / H as f32; let s = (r.iter().map(|v| (v - m) * (v - m)).sum::<f32>() / (H - 1) as f32).sqrt() + 1e-6; for (i, v) in r.iter_mut().enumerate() { *v = self.g[i] * (*v - m) / s + self.b[i]; } } y } }
struct Conv { w: [Vec<f32>; 3], b: Vec<f32> }
impl Conv { fn run(&self, x: &[f32]) -> Vec<f32> { let mut p = vec![0.0; (T + 2) * H]; p[H..(T + 1) * H].copy_from_slice(x); let mut y = vec![0.0; T * H]; for k in 0..3 { mul(&mut y, &p[k * H..(k + T) * H], &self.w[k], T, H, H); } for r in y.chunks_mut(H) { for (v, b) in r.iter_mut().zip(&self.b) { *v = (*v + b).max(0.0); } } y } }
struct Block { q: Vec<f32>, k: Vec<f32>, v: Vec<f32>, o: Vec<f32>, c: [Conv; 2], n: [Norm; 2], back: bool }
impl Block {
    fn run(&self, x: &[f32]) -> Vec<f32> {
        let h = self.n[0].run(x); let (mut q, mut k, mut v) = (vec![0.0; T * H], vec![0.0; T * H], vec![0.0; T * H]); mul(&mut q, &h, &self.q, T, H, H); mul(&mut k, &h, &self.k, T, H, H); mul(&mut v, &h, &self.v, T, H, H);
        let d = H / 4; let sc = 1.0 / (d as f32).sqrt(); let mut c = vec![0.0; T * H]; let mut a = [0f32; T];
        for hd in 0..4 { for i in 0..T { let (lo, hi) = if self.back { (i, T) } else { (0, i + 1) }; let qi = &q[i * H + hd * d..][..d]; let mut mx = f32::MIN; for j in lo..hi { let s = qi.iter().zip(&k[j * H + hd * d..][..d]).map(|(p, r)| p * r).sum::<f32>() * sc; a[j] = s; mx = mx.max(s); } let mut z = 0.0; for j in lo..hi { a[j] = (a[j] - mx).exp(); z += a[j]; } let o = &mut c[i * H + hd * d..][..d]; for j in lo..hi { let w = a[j] / z; for (x, y) in o.iter_mut().zip(&v[j * H + hd * d..][..d]) { *x += w * y; } } } }
        let mut y = x.to_vec(); mul(&mut y, &c, &self.o, T, H, H); let h = self.c[1].run(&self.c[0].run(&self.n[1].run(&y))); for (p, r) in y.iter_mut().zip(&h) { *p += r; } y
    }
}
struct Btc { mean: f32, std: f32, emb: Vec<f32>, pos: Vec<f32>, l: Vec<([Block; 2], Vec<f32>, Vec<f32>)>, ln: Norm, out: Vec<f32>, ob: Vec<f32> }
const POIDS: usize = 128 * 144 + 16 * (4 * H * H + 2 * (3 * H * H + H) + 4 * H) + 8 * (2 * H * H + H) + 2 * H + NC * H + NC;
/// Les réseaux, prêts à écouter : BTC, puis plusieurs exemplaires du second, entraînés séparément.
pub struct Nets { btc: Btc, lvc: Vec<Lvc> }
impl Nets {
    pub fn new(d: &[u8]) -> Option<Nets> { if d.len() < 8 { return None; } let f = |i: usize| f32::from_le_bytes([d[i], d[i + 1], d[i + 2], d[i + 3]]); let w: Vec<f32> = d[8..].chunks_exact(2).map(|b| half(u16::from_le_bytes([b[0], b[1]]))).collect(); if w.len() <= POIDS || (w.len() - POIDS) % Lvc::taille() != 0 { return None; } Some(Nets { btc: Btc::new(f(0), f(4), &w[..POIDS]), lvc: w[POIDS..].chunks_exact(Lvc::taille()).map(Lvc::new).collect() }) }
    /// Combien d'exemplaires du second réseau.
    pub fn seconds(&self) -> usize { self.lvc.len() }
    /// Un passage. `k` : 0 pour BTC, sinon le numéro du second réseau. Chaque passage est indépendant, on peut donc les répartir sur plusieurs cœurs.
    pub fn run(&self, k: usize, x: &[f32]) -> Vec<f32> { if k == 0 { let mut f = x.to_vec(); f.resize(T * NB, self.btc.mean); self.btc.run(&f) } else { self.lvc.get(k - 1).map_or(vec![], |n| n.run(x)) } }
}
impl Btc {
    fn new(mean: f32, std: f32, w: &[f32]) -> Btc {
        let mut p = 0; let mut g = |n: usize| { let s = w[p..p + n].to_vec(); p += n; s }; let emb = turn(&g(H * NB), H, NB); let mut l = vec![];
        for _ in 0..8 { let mut bl = |back| { let mut m = || turn(&g(H * H), H, H); let (q, k, v, o) = (m(), m(), m(), m()); let mut cv = || { let w = g(3 * H * H); let b = g(H); Conv { w: [0, 1, 2].map(|k| turn(&(0..H).flat_map(|o| w[(o * 3 + k) * H..(o * 3 + k + 1) * H].to_vec()).collect::<Vec<_>>(), H, H)), b } }; let c = [cv(), cv()]; let mut nm = || Norm { g: g(H), b: g(H) }; let n = [nm(), nm()]; Block { q, k, v, o, c, n, back } }; let b = [bl(false), bl(true)]; let li = turn(&g(2 * H * H), H, 2 * H); let bi = g(H); l.push((b, li, bi)); }
        let ln = Norm { g: g(H), b: g(H) }; let out = turn(&g(NC * H), NC, H); let ob = g(NC); let mut pos = vec![0.0; T * H]; for t in 0..T { for k in 0..64 { let a = t as f64 * (-(1e4f64.ln()) / 63.0 * k as f64).exp(); pos[t * H + k] = a.sin() as f32; pos[t * H + 64 + k] = a.cos() as f32; } } Btc { mean, std, emb, pos, l, ln, out, ob }
    }
    /// 108 images de spectre → 108 × 170 scores (log-probabilités).
    fn run(&self, f: &[f32]) -> Vec<f32> {
        let mut x = self.pos.clone(); let n: Vec<f32> = f.iter().map(|v| (v - self.mean) / self.std).collect(); mul(&mut x, &n, &self.emb, T, NB, H);
        for (b, li, bi) in &self.l { let (p, q) = (b[0].run(&x), b[1].run(&x)); let mut c = vec![0.0; T * 2 * H]; for t in 0..T { c[t * 2 * H..][..H].copy_from_slice(&p[t * H..][..H]); c[(t * 2 + 1) * H..][..H].copy_from_slice(&q[t * H..][..H]); } x = (0..T).flat_map(|_| bi.iter().copied()).collect(); mul(&mut x, &c, li, T, 2 * H, H); }
        let x = self.ln.run(&x); let mut y: Vec<f32> = (0..T).flat_map(|_| self.ob.iter().copied()).collect(); mul(&mut y, &x, &self.out, T, H, NC); for r in y.chunks_mut(NC) { let m = r.iter().cloned().fold(f32::MIN, f32::max); let z = r.iter().map(|v| (v - m).exp()).sum::<f32>().ln() + m; for v in r.iter_mut() { *v -= z; } } y
    }
}
/// Mono, 22 050 Hz, sinus cardinal fenêtré.
fn resample(s: &Sample) -> Vec<f32> { let n = s.len(); let x: Vec<f32> = if s.ch.len() == 1 { s.ch[0].clone() } else { (0..n).map(|i| 0.5 * (s.ch[0][i] + s.ch[1][i])).collect() }; let r = s.sr / SR; if (r - 1.0).abs() < 1e-6 { return x; }
    let fc = 0.94 / r.max(1.0); let hw = (18.0 * r.max(1.0)).ceil() as i64; const P: usize = 256; let mut tb = vec![0f32; (2 * hw as usize + 1) * (P + 1)]; let w = 2 * hw as usize + 1; for p in 0..=P { for k in 0..w { let t = (k as i64 - hw) as f32 - p as f32 / P as f32; let u = t / (hw as f32 + 1.0); tb[p * w + k] = if u.abs() >= 1.0 { 0.0 } else { let a = PI * t * fc; (if a.abs() < 1e-6 { 1.0 } else { a.sin() / a }) * fc * (0.42 + 0.5 * (PI * u).cos() + 0.08 * (2.0 * PI * u).cos()) }; } }
    let m = (n as f64 / r as f64) as usize; let mut o = vec![0.0; m]; for (i, y) in o.iter_mut().enumerate() { let q = i as f64 * r as f64; let k0 = q.floor() as i64; let p = ((q - k0 as f64) * P as f64).round() as usize; let (a, b) = (k0 - hw, k0 + hw + 1); if a >= 0 && b <= n as i64 { *y = x[a as usize..b as usize].iter().zip(&tb[p * w..]).map(|(u, v)| u * v).sum(); } else { for k in a..b { if k >= 0 && k < n as i64 { *y += x[k as usize] * tb[p * w + (k - a) as usize]; } } } } o }
/// Divise la cadence par deux.
fn halve(x: &[f32]) -> Vec<f32> { const L: i64 = 15; let h: Vec<f32> = (-L..=L).map(|k| { let t = k as f32; let a = PI * t * 0.5; (if k == 0 { 1.0 } else { a.sin() / a }) * 0.5 * (0.42 + 0.5 * (PI * t / 16.0).cos() + 0.08 * (2.0 * PI * t / 16.0).cos()) }).collect(); let n = x.len() as i64; (0..(n + 1) / 2).map(|i| { let c = i * 2; let mut y = 0.0; for (j, w) in h.iter().enumerate() { let k = c + j as i64 - L; if k >= 0 && k < n { y += x[k as usize] * w; } } y }).collect() }
/// Écart d'accord du morceau, en demi-tons (−0,5 à 0,5).
fn tuning(x: &[f32]) -> f32 { let n = 8192; let f = Fft::new(n); let (mut re, mut im) = (vec![0.0; n], vec![0.0; n]); let hop = (x.len() / 160).max(4096); let (mut a, mut b) = (0f64, 0f64); let mut p = 0;
    while p + n <= x.len() { for i in 0..n { re[i] = x[p + i] * (0.5 - 0.5 * (TAU * i as f32 / n as f32).cos()); im[i] = 0.0; } f.run(&mut re, &mut im, false); let m: Vec<f32> = (0..n / 2).map(|k| (re[k] * re[k] + im[k] * im[k]).sqrt()).collect(); let top = m.iter().cloned().fold(0.0, f32::max);
        for k in 60..760 { if m[k] > top * 0.05 && m[k] > m[k - 1] && m[k] >= m[k + 1] { let (l, c, r) = ((m[k - 1] + 1e-9).ln(), (m[k] + 1e-9).ln(), (m[k + 1] + 1e-9).ln()); let d = 0.5 * (l - r) / (l - 2.0 * c + r).min(-1e-6); let nt = 12.0 * ((k as f32 + d) * SR / n as f32 / 440.0).log2(); let w = m[k].sqrt() as f64; let ph = (TAU * nt) as f64; a += w * ph.cos(); b += w * ph.sin(); } } p += hop; }
    if a.hypot(b) < 1e-9 { 0.0 } else { (b.atan2(a) / std::f64::consts::TAU) as f32 } }
/// Spectre à échelle musicale depuis do1 : `bo` raies par octave sur `oc` octaves, une image tous les `hop` échantillons. Amplitudes brutes.
fn cqt(x: &[f32], tune: f32, bo: usize, oc: usize, hop: usize, q: f32) -> Vec<f32> {
    let nb = bo * oc; let fr = x.len() / hop + 1; let mut o = vec![0f32; fr * nb]; let mut y = x.to_vec(); let ker: Vec<(Vec<f32>, Vec<f32>, f32)> = (0..bo).map(|b| { let f = 32.703_197 * ((b as f32 + tune * bo as f32 / 12.0) / bo as f32 + (oc - 1) as f32).exp2(); let len = q * SR / f; let n = len.floor() as i64; let a = -(n / 2); let (mut c, mut s, mut z) = (vec![], vec![], 0f32); for k in 0..n { let w = 0.5 - 0.5 * (TAU * k as f32 / n as f32).cos(); let p = TAU * f * (k + a) as f32 / SR; c.push(w * p.cos()); s.push(w * p.sin()); z += w; } for v in c.iter_mut().chain(s.iter_mut()) { *v /= z; } (c, s, len.sqrt()) }).collect();
    let som = |s: &[f32], k: &[f32]| { let mut a = [0f32; 8]; let (s8, k8) = (s.chunks_exact(8), k.chunks_exact(8)); let fin: f32 = s8.remainder().iter().zip(k8.remainder()).map(|(u, v)| u * v).sum(); for (u, v) in s8.zip(k8) { for i in 0..8 { a[i] += u[i] * v[i]; } } a.iter().sum::<f32>() + fin };
    for l in 0..oc { let h = hop >> l; let g = (l as f32 * 0.5).exp2(); for t in 0..fr { let c = (t * h) as i64; for (b, (kc, ks, sc)) in ker.iter().enumerate() { let n = kc.len() as i64; let a = c - n / 2; let (d, e) = ((-a).clamp(0, n) as usize, (y.len() as i64 - a).clamp(0, n) as usize); if d >= e { continue; } let s = &y[(a + d as i64) as usize..(a + e as i64) as usize]; let (re, im) = (som(s, &kc[d..e]), som(s, &ks[d..e])); o[t * nb + (oc - 1 - l) * bo + b] = (re * re + im * im).sqrt() * sc * g; } } if l + 1 < oc { y = halve(&y); } } o
}
/// Temps du morceau par programmation dynamique autour du tempo. Vide si rien ne bat régulièrement.
pub(crate) fn beats(s: &Sample, bpm: f32) -> Vec<f32> { let (o, dt) = analysis::onset(s); let n = o.len(); if bpm <= 0.0 || n < 200 { return vec![]; } let p = 60.0 / bpm / dt; let w = 12usize; let m: Vec<f32> = (0..n).map(|i| { let (a, b) = (i.saturating_sub(w * 8), (i + w * 8).min(n)); o[a..b].iter().sum::<f32>() / (b - a) as f32 }).collect(); let mut y: Vec<f32> = (0..n).map(|i| (o[i] - m[i]).max(0.0)).collect(); let sd = (y.iter().map(|v| v * v).sum::<f32>() / n as f32).sqrt().max(1e-9); for v in &mut y { *v /= sd; } let y: Vec<f32> = (0..n).map(|i| { let g = |k: usize| y.get(k).copied().unwrap_or(0.0); g(i) + 0.6 * (g(i + 1) + g(i.wrapping_sub(1))) }).collect();
    let mut d = vec![0f32; n]; let mut bk = vec![usize::MAX; n]; for i in 0..n { let (a, b) = ((i as f32 - 1.6 * p).max(0.0) as usize, (i as f32 - 0.6 * p).max(0.0) as usize); let mut best = 0.0; for j in a..b { let v = d[j] - 90.0 * ((i - j) as f32 / p).ln().powi(2); if v > best { best = v; bk[i] = j; } } d[i] = y[i] + best; }
    let lo = n - (p * 1.2) as usize; let mut i = (lo..n).max_by(|a, b| d[*a].total_cmp(&d[*b])).unwrap(); let mut r = vec![]; loop { r.push(i); if bk[i] == usize::MAX { break; } i = bk[i]; } r.reverse(); let hit = r.iter().map(|k| y[*k]).sum::<f32>() / r.len() as f32; let av = y.iter().sum::<f32>() / n as f32; if r.len() < 6 || hit < av * 1.6 { return vec![]; }
    // Prolonge la grille jusqu'aux deux bouts du morceau.
    let half = 512.0 / s.sr; let mut t: Vec<f32> = r.iter().map(|k| *k as f32 * dt + half).collect(); let st = (t[t.len().min(9) - 1] - t[0]) / (t.len().min(9) - 1) as f32; while t[0] - st > 0.0 { t.insert(0, t[0] - st); } t }
/// Un passage à faire écouter : quel réseau, première image, nombre d'images.
struct Tour { k: usize, at: usize, n: usize }
pub struct Song { cq: Vec<f32>, cf: Vec<f32>, lp: Vec<f32>, wt: Vec<f32>, lf: Vec<f32>, wf: Vec<f32>, n: usize, nf: usize, tours: Vec<Tour>, fait: usize, gain: f32, pub bpm: f32, pub beats: Vec<f32>, pub dur: f32, pub tune: f32 }
/// Notes de chaque type : min maj dim aug min6 maj6 min7 minmaj7 maj7 7 dim7 hdim7 sus2 sus4.
const NOTES: [&[usize]; 14] = [&[0, 3, 7], &[0, 4, 7], &[0, 3, 6], &[0, 4, 8], &[0, 3, 7, 9], &[0, 4, 7, 9], &[0, 3, 7, 10], &[0, 3, 7, 11], &[0, 4, 7, 11], &[0, 4, 7, 10], &[0, 3, 6, 9], &[0, 3, 6, 10], &[0, 2, 7], &[0, 5, 7]];
/// Le même type, dit par le second réseau : triade, septième, sixte.
const DIT: [(usize, usize, usize); 14] = [(2, 0, 0), (1, 0, 0), (5, 0, 0), (6, 0, 0), (2, 0, 1), (1, 0, 1), (2, 2, 0), (2, 1, 0), (1, 1, 0), (1, 2, 0), (5, 3, 0), (5, 2, 0), (4, 0, 0), (3, 0, 0)];
impl Song {
    /// `ex` : nombre d'exemplaires du second réseau.
    pub fn new(s: &Sample, ex: usize) -> Song { let mut x = resample(s); let win = 2205; let mut e: Vec<f32> = x.chunks(win).map(|c| c.iter().map(|v| v * v).sum::<f32>() / c.len() as f32).collect(); e.sort_by(f32::total_cmp); let top = &e[e.len() / 2..]; let r = (top.iter().sum::<f32>() / top.len().max(1) as f32).sqrt(); let gain = if r > 1e-5 { 0.16 / r } else { 0.0 }; for v in &mut x { *v *= gain; }
        let tune = tuning(&x); let cq = cqt(&x, tune, 24, 6, HOP, 1.0 / ((1f32 / 24.0).exp2() - 1.0)); let cf = cqt(&x, tune, 36, 7, HOP / 4, 51.942); let (n, nf) = (cq.len() / NB, cf.len() / RAIES); let bpm = analysis::bpm(s);
        // BTC écoute 10 s à la fois, une fenêtre toutes les 5 s ; le second 23 s, avec 2,3 s en commun de chaque côté.
        let mut tours = vec![]; let mut at = 0; loop { let m = T.min(n - at); tours.push(Tour { k: 0, at, n: m }); if at + T >= n { break; } at += T / 2; } let mut at = 0; loop { let m = FEN.min(nf - at); for k in 1..=ex { tours.push(Tour { k, at, n: m }); } if at + FEN >= nf { break; } at = (at + FEN * 4 / 5).min(nf - FEN); }
        Song { n, nf, cq, cf, lp: vec![0.0; n * NC], wt: vec![0.0; n], lf: vec![0.0; nf * SORT], wf: vec![0.0; nf], tours, fait: 0, gain, bpm, beats: beats(s, bpm), dur: s.len() as f32 / s.sr, tune } }
    pub fn tours(&self) -> usize { self.tours.len() }
    /// Le réseau que demande un passage, et ce qu'il doit écouter.
    pub fn feat(&self, i: usize) -> (usize, Vec<f32>) { let Tour { k, at, n } = self.tours[i]; (k, if k == 0 { self.cq[at * NB..(at + n) * NB].iter().map(|v| (v + 1e-6).ln()).collect() } else { self.cf[at * RAIES..(at + n) * RAIES].to_vec() }) }
    /// Range la réponse d'un passage, fondue avec celles des passages voisins.
    pub fn put(&mut self, i: usize, y: &[f32]) { let Tour { k, at, n } = self.tours[i]; let (o, w, c, fr) = if k == 0 { (&mut self.lp, &mut self.wt, NC, self.n) } else { (&mut self.lf, &mut self.wf, SORT, self.nf) }; if y.len() < n * c { return; }
        for t in 0..n { let g = if k == 0 { if at == 0 && t < T / 2 { 1.0 } else { 0.05 + (1.0 - ((t as f32 + 0.5) / (T / 2) as f32 - 1.0).abs()) } } else { let b = FEN as f32 / 5.0; let a = if at == 0 { b } else { t as f32 + 0.5 }; let z = if at + n >= fr { b } else { (n - t) as f32 - 0.5 }; (a.min(z) / b).min(1.0) }; for q in 0..c { o[(at + t) * c + q] += y[t * c + q] * g; } w[at + t] += g; } self.fait += 1; }
    /// Un passage de plus, l'un après l'autre ; renvoie l'avancement de 0 à 1.
    pub fn step(&mut self, net: &Nets) -> f32 { if self.fait < self.tours.len() { let i = self.fait; let (k, x) = self.feat(i); let y = net.run(k, &x); self.put(i, &y); } self.fait as f32 / self.tours.len() as f32 }
    /// Découpe le morceau en demi-temps, entre 0,2 et 0,4 s : un accord y change rarement en cours de route. Sans temps réguliers, en tranches de 93 ms.
    fn grille(&self) -> (Vec<f32>, bool) { let b = &self.beats; if b.len() < 8 { return ((0..self.n).map(|t| if t == 0 { 0.0 } else { (t as f32 - 0.5) * DT }).filter(|t| *t < self.dur).collect(), false); }
        let mut e: Vec<f32> = b.windows(2).map(|w| w[1] - w[0]).collect(); e.sort_by(f32::total_cmp); let p = e[e.len() / 2]; let s = if p < 0.42 { 1 } else if p < 0.75 { 2 } else { 4 }; let q = p / s as f32; let mut g: Vec<f32> = vec![]; for w in b.windows(2) { for k in 0..s { g.push(w[0] + (w[1] - w[0]) * k as f32 / s as f32); } } g.push(b[b.len() - 1]); g.retain(|t| *t < self.dur);
        let mut av = vec![]; let mut t = g[0]; while t > q * 0.6 { t -= q; av.push(t); } av.reverse(); av.extend(g); av[0] = 0.0; while av[av.len() - 1] < self.dur - q * 0.6 { av.push(av[av.len() - 1] + q); } (av, true) }
    /// Avis réunis sur chaque tranche : le second réseau pèse trois quarts, BTC un quart. « Pas d'accord » doit être plus sûr de lui que le reste.
    fn avis(&self, g: &[f32]) -> Vec<f32> { let mut o = vec![0f32; g.len() * NC]; let ln = |v: f32| (v + 1e-6).ln();
        for (i, r) in o.chunks_exact_mut(NC).enumerate() { let (a, z) = (g[i], g.get(i + 1).copied().unwrap_or(self.dur)); let bo = |dt: f32, n: usize| { let u = ((a / dt).round() as usize).min(n - 1); (u, ((z / dt).round() as usize).clamp(u + 1, n)) };
            let (u, v) = bo(DT, self.n); for t in u..v { let w = 0.25 / (v - u) as f32 / self.wt[t].max(1e-6); for (x, y) in r.iter_mut().zip(&self.lp[t * NC..][..NC]) { *x += y * w; } }
            let (u, v) = bo(DT / 4.0, self.nf); let w = 0.75 / (v - u) as f32; for t in u..v { let z = 1.0 / self.wf[t].max(1e-6); let l: [f32; SORT] = std::array::from_fn(|k| ln(self.lf[t * SORT + k] * z)); for (q, (tr, se, si)) in DIT.iter().enumerate() { let e = l[73 + se] + l[77 + si]; for n in 0..12 { r[n * 14 + q] += w * (l[(tr - 1) * 12 + n + 1] + e); } } r[169] += w * (l[0] - 3.0); } r[168] = f32::MIN; } o }
    /// Un morceau qui tourne en boucle redit ses accords : on cherche la longueur du tour (1,5 à 16 mesures), puis chaque instant écoute aussi les autres tours, d'autant plus qu'ils lui ressemblent. Une note couverte par la voix au premier tour est souvent claire au deuxième.
    fn boucles(em: &mut [f32]) { let n = em.len() / NC; let f: Vec<[f32; 12]> = em.chunks_exact(NC).map(|r| { let m = r.iter().cloned().fold(f32::MIN, f32::max); let mut f = [0f32; 12]; for c in 0..168 { let p = (r[c] - m).exp(); if p > 1e-5 { for (i, k) in NOTES[c % 14].iter().enumerate() { f[(c / 14 + k) % 12] += p * if i == 0 { 1.5 } else { 1.0 }; } } } let a = f.iter().sum::<f32>() / 12.0; for v in &mut f { *v -= a; } let z = f.iter().map(|v| v * v).sum::<f32>().sqrt() + 1e-6; for v in &mut f { *v /= z; } f }).collect();
        let pr = |a: usize, b: usize| f[a].iter().zip(&f[b]).map(|(x, y)| x * y).sum::<f32>(); let c: Vec<(usize, f32)> = [12, 16, 24, 32, 48, 64, 96, 128].into_iter().filter(|p| 2 * n > 3 * p).map(|p| (p, (p..n).map(|t| pr(t, t - p)).sum::<f32>() / (n - p) as f32)).collect(); let m = c.iter().map(|x| x.1).fold(0.0, f32::max); if m < 0.75 { return; } let p = c.iter().find(|x| x.1 > m - 0.03).unwrap().0;
        let old = em.to_vec(); for (t, r) in em.chunks_exact_mut(NC).enumerate() { let mut z = 1.0; for u in (t % p..n).step_by(p) { let w = 0.3 * pr(t, u); if u == t || w <= 0.0 { continue; } z += w; for (a, b) in r.iter_mut().zip(&old[u * NC..][..NC]) { *a += w * b; } } for a in r.iter_mut() { *a /= z; } r[168] = f32::MIN; } }
    /// Tonalité la plus probable du morceau, puis petit malus aux accords qui en sortent : il départage deux lectures proches, sans interdire un emprunt.
    fn tonalite(em: &mut [f32]) { let mut hors = [[0f32; 168]; 12]; for (k, h) in hors.iter_mut().enumerate() { for (c, v) in h.iter_mut().enumerate() { let (r, q) = (c / 14, c % 14); *v = NOTES[q].iter().filter(|i| [1, 3, 6, 8, 10].contains(&((r + *i + 12 - k) % 12))).count().min(2) as f32; if (r + 12 - k) % 12 == 4 && (q == 1 || q == 9) { *v = 0.5; } } }
        let mut s = [0f32; 12]; for r in em.chunks_exact(NC) { let m = r.iter().cloned().fold(f32::MIN, f32::max); let p: Vec<f32> = r.iter().map(|v| (v - m).exp()).collect(); let z: f32 = p.iter().sum(); for (s, h) in s.iter_mut().zip(&hors) { *s += p.iter().zip(h).map(|(a, b)| a * b).sum::<f32>() / z; } }
        let k = (0..12).min_by(|a, b| s[*a].total_cmp(&s[*b])).unwrap(); for r in em.chunks_exact_mut(NC) { for (v, h) in r.iter_mut().zip(&hors[k]) { *v -= 0.4 * h; } } }
    /// Suite d'accords. `lv` : 0 majeur/mineur, 1 avec septièmes, 2 tout. `stay` : résistance au changement, 1 en temps normal.
    pub fn read(&self, lv: u32, stay: f32) -> String {
        // Qualités : min maj dim aug min6 maj6 min7 minmaj7 maj7 7 dim7 hdim7 sus2 sus4
        let map: [usize; 14] = match lv { 0 => [0, 1, 0, 1, 0, 1, 0, 0, 1, 1, 0, 0, 1, 1], 1 => [0, 1, 2, 3, 0, 1, 6, 6, 8, 9, 2, 11, 1, 1], _ => [0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13] }; if self.nf == 0 || self.fait < self.tours.len() { return "{}".into(); }
        let (g, regle) = self.grille(); let n = g.len(); let mut av = self.avis(&g); if regle { Self::boucles(&mut av); } Self::tonalite(&mut av); let stay = stay * if regle { 0.7 } else { 3.0 }; let fin = |i: usize| g.get(i).copied().unwrap_or(self.dur);
        let mut em = vec![f32::MIN; n * NC]; for (e, r) in em.chunks_exact_mut(NC).zip(av.chunks_exact(NC)) { let m = r.iter().cloned().fold(f32::MIN, f32::max); let mut a = [0f32; NC]; for c in 0..168 { a[c / 14 * 14 + map[c % 14]] += (r[c] - m).exp(); } a[169] = (r[169] - m).exp(); let z: f32 = a.iter().sum(); for c in 0..NC { if c != 168 && (c > 168 || map[c % 14] == c % 14) { e[c] = (a[c] / z + 1e-6).ln(); } } }
        let mut v = em[..NC].to_vec(); let mut bk = vec![0u8; n * NC]; for t in 1..n { let (bi, bv) = v.iter().enumerate().fold((0, f32::MIN), |m, (i, x)| if *x > m.1 { (i, *x) } else { m }); for c in 0..NC { let jump = bv - stay; if v[c] >= jump { bk[t * NC + c] = c as u8; } else { v[c] = jump; bk[t * NC + c] = bi as u8; } v[c] = if em[t * NC + c] == f32::MIN { f32::MIN } else { v[c] + em[t * NC + c] }; } }
        let mut c = (0..NC).max_by(|a, b| v[*a].total_cmp(&v[*b])).unwrap(); let mut p = vec![0usize; n]; for t in (0..n).rev() { p[t] = c; if t > 0 { c = bk[t * NC + c] as usize; } }
        let mut seg: Vec<(usize, usize, usize)> = vec![]; for t in 0..n { match seg.last_mut() { Some(l) if l.2 == p[t] => l.1 = t + 1, _ => seg.push((t, t + 1, p[t])) } }
        let mut o = format!("{{\"dur\":{:.4},\"bpm\":{},\"tune\":{:.3},\"beats\":[{}],\"chords\":[", self.dur, self.bpm, self.tune, self.beats.iter().map(|b| format!("{:.3}", b)).collect::<Vec<_>>().join(",")); let mut first = true;
        for (i0, i1, c) in seg { let (t0, t1) = (fin(i0), fin(i1)); let cf = (i0..i1).map(|i| em[i * NC + c].exp()).sum::<f32>() / (i1 - i0) as f32; let a = ((t0 / DT).round() as usize).min(self.n - 1); let t = ((t1 / DT).round() as usize).clamp(a + 1, self.n); let (mut ch, mut bs) = ([0f32; 12], [0f32; 12]); for i in a..t { for b in 0..NB { let m = self.cq[i * NB + b]; let pc = ((b + 1) / 2) % 12; if (24..120).contains(&b) { ch[pc] += m; } if b < 64 { bs[pc] += m * m; } } } let mx = ch.iter().cloned().fold(1e-9, f32::max); let bt: f32 = bs.iter().sum::<f32>().max(1e-9); let e = (a..t).flat_map(|i| self.cq[i * NB..(i + 1) * NB].iter()).map(|x| x * x).sum::<f32>() / ((t - a) as f32) / self.gain.max(1e-9).powi(2);
            if !first { o.push(','); } first = false; o += &format!("{{\"a\":{:.3},\"b\":{:.3},\"r\":{},\"q\":{},\"p\":{:.2},\"e\":{:.6},\"n\":[{}],\"f\":[{}]}}", t0, t1, if c == 169 { -1 } else { c as i32 / 14 }, if c == 169 { 0 } else { c % 14 }, cf, e, ch.iter().map(|x| format!("{:.2}", x / mx)).collect::<Vec<_>>().join(","), bs.iter().map(|x| format!("{:.2}", x / bt)).collect::<Vec<_>>().join(",")); }
        o += "]}"; o
    }
}

//! Sonie (BS.1770), tempo, tonalité, transitoires, étirement temporel et encodeur FLAC.
use crate::dsp::*; use crate::fx::pv_frame; use crate::inst::Sample; use std::f32::consts::{PI, TAU};

pub struct Lufs { f: [Biquad; 2], sr: f32, acc: f64, n: usize, hop: usize, q: [f64; 30], i: usize, blocks: Vec<f32>, pub m: f32, pub s: f32, pub integ: f32, pub tp: f32, prev: [f32; 2] }
impl Lufs {
    pub fn new(sr: f32) -> Self { Self { f: [Biquad::new(Bq::HighShelf, 1681.97, 0.7072, 4.0, sr), Biquad::new(Bq::Hp, 38.135, 0.5003, 0.0, sr)], sr, acc: 0.0, n: 0, hop: (sr * 0.1) as usize, q: [0.0; 30], i: 0, blocks: Vec::with_capacity(40000), m: -70.0, s: -70.0, integ: -70.0, tp: 0.0, prev: [0.0; 2] } }
    pub fn reset(&mut self) { let s = Self::new(self.sr); *self = s; }
    pub fn run(&mut self, l: &[f32], r: &[f32]) {
        for i in 0..l.len() { for (c, x) in [(0, l[i]), (1, r[i])] { let t = self.f[0].run(x, c); let y = self.f[1].run(t, c); self.acc += (y * y) as f64; let mid = (0.5 * (self.prev[c] + x)).abs() + (x - self.prev[c]).abs() * 0.16 * ((self.prev[c] * x > 0.0) as u8 as f32); self.tp = self.tp.max(x.abs()).max(mid.min(x.abs().max(self.prev[c].abs()) * 1.4)); self.prev[c] = x; }
            self.n += 1; if self.n >= self.hop { let e = self.acc / self.n as f64; self.acc = 0.0; self.n = 0; self.q[self.i % 30] = e; self.i += 1;
                let avg = |k: usize| { let k = k.min(self.i); (0..k).map(|j| self.q[(self.i - 1 - j) % 30]).sum::<f64>() / k.max(1) as f64 }; let lu = |e: f64| (-0.691 + 10.0 * e.max(1e-10).log10()) as f32; let m = avg(4); self.m = lu(m); self.s = lu(avg(30));
                if self.i >= 4 && self.blocks.len() < 40000 { self.blocks.push(m as f32); if self.i % 5 == 0 { self.integ = self.gated(); } } } }
    }
    pub fn gated(&self) -> f32 { let th = |t: f32| (10f32).powf((t + 0.691) / 10.0); let mean = |t: f32| { let (mut s, mut n) = (0f64, 0u32); for b in &self.blocks { if *b > t { s += *b as f64; n += 1; } } if n == 0 { 0.0 } else { s / n as f64 } }; let a = mean(th(-70.0)); if a <= 0.0 { return -70.0; } let g = mean((a * 0.1) as f32); (-0.691 + 10.0 * g.max(1e-10).log10()) as f32 }
}
fn mono(s: &Sample) -> Vec<f32> { let n = s.len(); if s.ch.len() == 1 { s.ch[0].clone() } else { (0..n).map(|i| 0.5 * (s.ch[0][i] + s.ch[1][i])).collect() } }
/// Flux spectral : (enveloppe d'attaques, durée d'un pas en s).
pub(crate) fn onset(s: &Sample) -> (Vec<f32>, f32) {
    let x = mono(s); let n = 1024; let hop = 256; let f = Fft::new(n); let mut prev = vec![0f32; n / 2]; let mut o = vec![]; let (mut re, mut im) = (vec![0.0; n], vec![0.0; n]); let win: Vec<f32> = (0..n).map(|i| 0.5 - 0.5 * (TAU * i as f32 / n as f32).cos()).collect(); let mut p = 0;
    while p + n <= x.len() { for i in 0..n { re[i] = x[p + i] * win[i]; im[i] = 0.0; } f.run(&mut re, &mut im, false); let mut v = 0.0; for k in 1..n / 2 { let m = (1.0 + 60.0 * (re[k] * re[k] + im[k] * im[k]).sqrt()).ln(); v += (m - prev[k]).max(0.0); prev[k] = m; } o.push(v); p += hop; }
    (o, hop as f32 / s.sr)
}
pub fn bpm(s: &Sample) -> f32 {
    let (o, dt) = onset(s); if o.len() < 64 { return 0.0; } let m = o.iter().sum::<f32>() / o.len() as f32; let y: Vec<f32> = o.iter().map(|v| (v - m).max(-m)).collect(); let n = y.len().min(12000);
    let ac = |lag: f32| -> f32 { let k = lag as usize; let f = lag - k as f32; if k + 2 >= n { return 0.0; } let mut s = 0.0; for i in 0..n - k - 1 { s += y[i] * (y[i + k] * (1.0 - f) + y[i + k + 1] * f); } s / (n - k - 1) as f32 };
    let score = |b: f32| { let l = 60.0 / b / dt; (ac(l) + 0.6 * ac(l * 2.0) + 0.5 * ac(l * 4.0) + 0.3 * ac(l * 8.0)) * (-(b / 118.0).log2().powi(2) * 0.55).exp() };
    let mut best = (0.0, f32::MIN); let mut b = 62.0; while b < 200.0 { let v = score(b); if v > best.1 { best = (b, v); } b += 0.5; }
    let c = best.0; let mut b = c - 0.6; while b < c + 0.6 { let v = score(b); if v > best.1 { best = (b, v); } b += 0.05; } let r = best.0.round(); if (best.0 - r).abs() < 0.3 { r } else { (best.0 * 10.0).round() / 10.0 }
}
/// 0..11 majeur (do..si), 12..23 mineur.
pub fn key(s: &Sample) -> i32 {
    let x = mono(s); let n = 8192; let f = Fft::new(n); let mut ch = [0f64; 12]; let (mut re, mut im) = (vec![0.0; n], vec![0.0; n]); let hop = (x.len() / 400).max(4096); let mut p = 0; if x.len() < n { return -1; }
    while p + n <= x.len() { for i in 0..n { re[i] = x[p + i] * (0.5 - 0.5 * (TAU * i as f32 / n as f32).cos()); im[i] = 0.0; } f.run(&mut re, &mut im, false); let mg: Vec<f32> = (0..n / 2).map(|k| (re[k] * re[k] + im[k] * im[k]).sqrt()).collect(); for k in 2..n / 2 - 2 { let fr = k as f32 * s.sr / n as f32; if fr < 60.0 || fr > 2000.0 { continue; } if mg[k] > mg[k - 1] && mg[k] >= mg[k + 1] { let d = 0.5 * (mg[k + 1] - mg[k - 1]) / (2.0 * mg[k] - mg[k - 1] - mg[k + 1]).max(1e-9); let fr = (k as f32 + d) * s.sr / n as f32; let m = 69.0 + 12.0 * (fr / 440.0).log2(); let pc = (m.round() as i32).rem_euclid(12) as usize; let w = 1.0 - 2.0 * (m - m.round()).abs(); ch[pc] += (mg[k].sqrt() * w.max(0.0) / (1.0 + fr / 600.0)) as f64; } } p += hop; }
    let maj = [6.35, 2.23, 3.48, 2.33, 4.38, 4.09, 2.52, 5.19, 2.39, 3.66, 2.29, 2.88]; let min = [6.33, 2.68, 3.52, 5.38, 2.60, 3.53, 2.54, 4.75, 3.98, 2.69, 3.34, 3.17]; let cm = ch.iter().sum::<f64>() / 12.0; if cm <= 0.0 { return -1; } let mut best = (-1, -2.0);
    for (o, pr) in [(0, maj), (12, min)] { let pm = pr.iter().sum::<f64>() / 12.0; for k in 0..12 { let (mut a, mut b, mut c) = (0.0, 0.0, 0.0); for i in 0..12 { let u = ch[(i + k) % 12] - cm; let v = pr[i] - pm; a += u * v; b += u * u; c += v * v; } let r = a / (b * c).sqrt().max(1e-12); if r > best.1 { best = (o + k as i32, r); } } } best.0
}
pub fn slices(s: &Sample, sens: f32, max: usize) -> Vec<f32> {
    let (o, dt) = onset(s); let mut out = vec![0.0]; let n = o.len(); let pk = o.iter().cloned().fold(0.0, f32::max); let k = 1.2 + (1.0 - sens) * 2.5; let mut last = 0usize;
    for i in 2..n.saturating_sub(2) { let a = i.saturating_sub(24); let b = (i + 24).min(n); let m = o[a..b].iter().sum::<f32>() / (b - a) as f32; if o[i] > m * k && o[i] > pk * 0.08 && o[i] >= o[i - 1] && o[i] > o[i + 1] && (i - last) as f32 * dt > 0.06 { let t = (i as f32 * dt + 512.0 / s.sr - 0.008).max(0.0); if t > 0.05 { out.push(t); last = i; } if out.len() >= max { break; } } } out
}
/// Vocodeur de phase : durée x `ratio`, hauteur + `semi` demi-tons.
pub fn stretch(s: &Sample, ratio: f32, semi: f32) -> Sample {
    let n = 2048; let hs = 512usize; let pr = (semi / 12.0).exp2(); let ha = hs as f64 / ratio as f64; let len = (s.len() as f64 * ratio as f64) as usize; let f = Fft::new(n); let win: Vec<f32> = (0..n).map(|i| (0.5 - 0.5 * (2.0 * PI * i as f32 / n as f32).cos()).sqrt()).collect(); let chn = s.ch.len(); let mut out = vec![vec![0f32; len + n * 2]; chn]; let b = n / 2 + 1;
    let mut ph = vec![vec![0f32; b]; chn]; let mut sy = vec![vec![0f32; b]; chn]; let frames = len / hs + 4; let (mut re, mut im) = (vec![0.0; n], vec![0.0; n]); let mut lastp = -1i64; let mut pe = 0f32;
    for fr in 0..frames { let p = (fr as f64 * ha) as i64 - (n / 2) as i64; let d = if fr == 0 { hs as i64 } else { p - lastp }; lastp = p; let mut e = 0.0; for i in 0..n { let x = s.get(0, p + i as i64); e += x * x; } let tr = e > pe * 3.0 && e > 0.01; pe = e;
        for c in 0..chn { for i in 0..n { re[i] = s.get(c, p + i as i64) * win[i]; im[i] = 0.0; } f.run(&mut re, &mut im, false); let mut mg = vec![0f32; b];
            for k in 0..b { mg[k] = (re[k] * re[k] + im[k] * im[k]).sqrt(); let a = im[k].atan2(re[k]); let w = TAU * k as f32 / n as f32; let mut dp = a - ph[c][k] - w * d as f32; dp -= TAU * (dp / TAU).round(); ph[c][k] = a; let om = w + dp / (d.max(1) as f32); if fr == 0 || tr { sy[c][k] = a; } else { sy[c][k] = (sy[c][k] + om * hs as f32) % TAU; } }
            // Verrouillage de phase autour des pics : garde les attaques nettes.
            let base = sy[c].clone(); let mut k = 1; while k + 1 < b { if mg[k] > mg[k - 1] && mg[k] >= mg[k + 1] { let rot = base[k] - ph[c][k]; let mut j = k; while j > 1 && mg[j - 1] < mg[j] { j -= 1; sy[c][j] = ph[c][j] + rot; } let mut j = k; while j + 1 < b && mg[j + 1] < mg[j] { j += 1; sy[c][j] = ph[c][j] + rot; } } k += 1; }
            for k in 0..b { let (s0, c0) = sy[c][k].sin_cos(); re[k] = mg[k] * c0; im[k] = mg[k] * s0; } im[0] = 0.0; im[b - 1] = 0.0; for k in 1..n / 2 { re[n - k] = re[k]; im[n - k] = -im[k]; } f.run(&mut re, &mut im, true); let o = fr * hs; for i in 0..n { if o + i < out[c].len() { out[c][o + i] += re[i] * win[i] * 0.5; } } } }
    for c in out.iter_mut() { c.drain(..n / 2); c.truncate(len); }
    if semi.abs() > 0.001 { for c in out.iter_mut() { let mut st = Stft::new(n); let (mut p, mut q) = (vec![0.0; b], vec![0.0; b]); let l = c.len(); c.extend(std::iter::repeat(0.0).take(n)); for x in c.iter_mut() { *x = st.run(*x, |a, b| pv_frame(a, b, &mut p, &mut q, pr, 1.0, 512.0)); } c.drain(..n); c.truncate(l); } }
    Sample { ch: out, sr: s.sr }
}

struct Bits { o: Vec<u8>, a: u64, n: u32 }
impl Bits { fn put(&mut self, v: u64, n: u32) { if n == 0 { return; } for i in (0..n).rev() { self.a = self.a << 1 | (v >> i & 1); self.n += 1; if self.n == 8 { self.o.push(self.a as u8); self.a = 0; self.n = 0; } } } fn align(&mut self) { while self.n != 0 { self.put(0, 1); } } }
fn crc8(d: &[u8]) -> u8 { let mut c = 0u8; for b in d { c ^= b; for _ in 0..8 { c = if c & 0x80 != 0 { c << 1 ^ 0x07 } else { c << 1 }; } } c }
fn crc16(d: &[u8]) -> u16 { let mut c = 0u16; for b in d { c ^= (*b as u16) << 8; for _ in 0..8 { c = if c & 0x8000 != 0 { c << 1 ^ 0x8005 } else { c << 1 }; } } c }
/// FLAC sans perte (prédicteurs fixes + Rice), 16 ou 24 bits.
pub fn flac(s: &Sample, bits: u32) -> Vec<u8> {
    let ch = s.ch.len(); let n = s.len(); let bs = 4096usize; let sr = s.sr as u64; let mx = ((1i64 << (bits - 1)) - 1) as f32; let mut w = Bits { o: b"fLaC".to_vec(), a: 0, n: 0 };
    w.put(1, 1); w.put(0, 7); w.put(34, 24); w.put(bs as u64, 16); w.put(bs as u64, 16); w.put(0, 24); w.put(0, 24); w.put(sr, 20); w.put(ch as u64 - 1, 3); w.put(bits as u64 - 1, 5); w.put(n as u64, 36); for _ in 0..16 { w.put(0, 8); }
    let (mut p, mut fr) = (0, 0u64);
    while p < n { let m = bs.min(n - p); let st = w.o.len(); w.put(0b11111111111110, 14); w.put(0, 2); w.put(7, 4); w.put(0, 4); w.put(ch as u64 - 1, 4); w.put(if bits == 16 { 4 } else { 6 }, 3); w.put(0, 1);
        if fr < 0x80 { w.put(fr, 8); } else if fr < 0x800 { w.put(0xC0 | fr >> 6, 8); w.put(0x80 | fr & 63, 8); } else if fr < 0x10000 { w.put(0xE0 | fr >> 12, 8); w.put(0x80 | fr >> 6 & 63, 8); w.put(0x80 | fr & 63, 8); } else { w.put(0xF0 | fr >> 18, 8); w.put(0x80 | fr >> 12 & 63, 8); w.put(0x80 | fr >> 6 & 63, 8); w.put(0x80 | fr & 63, 8); }
        w.put(m as u64 - 1, 16); let c = crc8(&w.o[st..]); w.put(c as u64, 8);
        for c in 0..ch { let x: Vec<i64> = s.ch[c][p..p + m].iter().map(|v| (v.clamp(-1.0, 1.0) * mx).round() as i64).collect(); let mut res = x.clone(); let mut best = (0usize, res.iter().map(|v| v.unsigned_abs()).sum::<u64>(), res.clone()); for o in 1..=4.min(m.saturating_sub(1)) { for i in (o..m).rev() { res[i] -= res[i - 1]; } let t: u64 = res[o..].iter().map(|v| v.unsigned_abs()).sum(); if t < best.1 { best = (o, t, res.clone()); } }
            let (o, tot, res) = best; w.put(0, 1); w.put(8 + o as u64, 6); w.put(0, 1); let mask = (1u64 << bits) - 1; for v in &x[..o] { w.put(*v as u64 & mask, bits); } let av = tot / (m - o).max(1) as u64; let mut k = 0u32; while k < 30 && (1u64 << k) < av.max(1) { k += 1; } w.put(1, 2); w.put(0, 4); w.put(k as u64, 5); for v in &res[o..] { let u = if *v >= 0 { (*v as u64) << 1 } else { ((-*v as u64) << 1) - 1 }; let mut q = u >> k; while q >= 32 { w.put(0, 32); q -= 32; } w.put(1, q as u32 + 1); w.put(u & ((1u64 << k) - 1), k); } }
        w.align(); let c = crc16(&w.o[st..]); w.put(c as u64, 16); p += m; fr += 1; }
    w.o
}

/// Note jouée par un son court, en numéro MIDI avec ses centièmes, ou -1 s'il n'en a pas de claire (percussion, bruit, accord). Le détecteur couvre 70 à 1000 Hz : trois passages, le son étant tenu pour deux fois plus aigu puis deux fois plus grave, couvrent aussi les 808 et les cloches.
pub fn note(s: &Sample) -> f32 {
    let n = s.len().min((s.sr * 4.0) as usize); if n < (s.sr * 0.04) as usize { return -1.0; } let mono: Vec<f32> = (0..n).map(|i| s.ch.iter().map(|c| c[i]).sum::<f32>() / s.ch.len() as f32).collect(); let pk = mono.iter().fold(0f32, |m, x| m.max(x.abs())); if pk < 1e-4 { return -1.0; }
    let mut all: Vec<(f32, f32, f32)> = vec![]; for (k, w) in [(1.0f32, 1.0f32), (2.0, 0.93), (0.5, 0.86)] {
        let mut d = crate::pitch::Detector::new(s.sr * k); let mut v: Vec<(f32, f32)> = vec![]; let mut tot = 0.0; for x in mono.iter().chain(std::iter::repeat_n(&0.0, 512)) { if d.push(x / pk) { let l = d.level; if l < 0.01 { continue; } tot += l; if d.conf > 0.82 && d.f0 > 0.0 { let f = d.f0 / k; if (24.0..4500.0).contains(&f) { v.push((69.0 + 12.0 * (f / 440.0).log2(), l * d.conf)); } } } }
        if v.len() < 4 || tot <= 0.0 { continue; } v.sort_by(|a, b| a.0.total_cmp(&b.0)); let sw: f32 = v.iter().map(|x| x.1).sum(); let mut a = 0.0; let mut m = v[0].0; for x in &v { a += x.1; if a >= sw * 0.5 { m = x.0; break; } }
        let pres: Vec<_> = v.iter().filter(|x| (x.0 - m).abs() < 0.6).collect(); let q: f32 = pres.iter().map(|x| x.1).sum::<f32>(); let note = pres.iter().map(|x| x.0 * x.1).sum::<f32>() / q; all.push((q / tot * w, q / tot, note)); }
    // Un son périodique l'est aussi sur une période double : à qualité voisine, l'octave du dessus est la vraie note.
    let Some(mut b) = all.iter().copied().max_by(|a, b| a.0.total_cmp(&b.0)) else { return -1.0 }; while let Some(h) = all.iter().copied().find(|x| (x.2 - b.2 - 12.0).abs() < 0.6 && x.1 > b.1 * 0.6) { b = h; }
    if b.1 > 0.45 { b.2 } else { -1.0 }
}

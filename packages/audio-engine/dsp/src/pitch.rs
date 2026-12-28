//! Détection de hauteur (YIN) et resynthèse PSOLA avec formants indépendants.
use crate::dsp::*;

pub struct Detector { sr: f32, ds: usize, lp: Biquad, lp2: Biquad, buf: Vec<f32>, w: usize, c: usize, hop: usize, d: Vec<f32>, pub f0: f32, pub conf: f32, pub level: f32, full: Vec<f32>, fw: usize }
impl Detector {
    pub fn new(sr: f32) -> Self {
        let ds = (sr / 11025.0).round().max(1.0) as usize;
        Self { sr, ds, lp: Biquad::new(Bq::Lp, 2200.0, 0.6, 0.0, sr), lp2: Biquad::new(Bq::Hp, 60.0, 0.7, 0.0, sr), buf: vec![0.0; 1024], w: 0, c: 0,
            hop: (sr * 0.005) as usize, d: vec![0.0; 220], f0: 0.0, conf: 0.0, level: 0.0, full: vec![0.0; 8192], fw: 0 }
    }
    pub fn sr(&self) -> f32 { self.sr }
    /// Renvoie true quand une nouvelle estimation est disponible.
    pub fn push(&mut self, x: f32) -> bool {
        let y = self.lp2.run(self.lp.run(x, 0), 0);
        self.fw = (self.fw + 1) & 8191; self.full[self.fw] = y;
        self.c += 1;
        if self.c % self.ds == 0 { self.w = (self.w + 1) & 1023; self.buf[self.w] = y; }
        if self.c >= self.hop * self.ds { self.c = 0; }
        if self.c % self.hop == 0 { self.detect(); return true; }
        false
    }
    fn detect(&mut self) {
        let sr = self.sr / self.ds as f32;
        let (tmin, tmax) = ((sr / 1000.0) as usize, ((sr / 70.0) as usize).min(self.d.len() - 2));
        let win = 300usize;
        let mut x = [0f32; 520]; let tot = win + tmax + 1;
        for i in 0..tot.min(520) { x[i] = self.buf[(self.w + 1024 + 1 + i - tot) & 1023]; }
        let e: f32 = x[..tot.min(520)].iter().map(|v| v * v).sum::<f32>() / tot as f32;
        self.level = e.sqrt();
        if e < 1e-7 { self.conf = 0.0; return; }
        let mut run = 0.0; self.d[0] = 1.0;
        for t in 1..=tmax { let mut s = 0.0; for i in 0..win { let v = x[i] - x[i + t]; s += v * v; } run += s; self.d[t] = if run > 0.0 { s * t as f32 / run } else { 1.0 }; }
        let mut best = 0; let mut t = tmin.max(2);
        while t < tmax { if self.d[t] < 0.15 { while t + 1 < tmax && self.d[t + 1] < self.d[t] { t += 1; } best = t; break; } t += 1; }
        if best == 0 { let mut m = 0.35; for t in tmin.max(2)..tmax { if self.d[t] < m { m = self.d[t]; best = t; } } }
        if best == 0 { self.conf = 0.0; return; }
        self.conf = 1.0 - self.d[best];
        let par = |a: f32, b: f32, c: f32| { let den = a - 2.0 * b + c; if den.abs() < 1e-12 { 0.0 } else { (0.5 * (a - c) / den).clamp(-1.0, 1.0) } };
        let coarse = (best as f32 + par(self.d[best - 1], self.d[best], self.d[best + 1])) * self.ds as f32;
        // Affinage à pleine résolution autour du premier résultat.
        let r = self.ds as i32 + 1; let c0 = coarse.round() as i32; let wn = 900usize;
        let get = |i: i32| self.full[((self.fw as i32 + 8192 - i) & 8191) as usize];
        let (mut bv, mut bi) = (f32::MAX, c0); let mut vals = [0f32; 24];
        for (k, t) in ((c0 - r - 1)..=(c0 + r + 1)).enumerate() { if k >= 24 { break; }
            let mut s = 0.0; let mut i = 0; while i < wn { let v = get(i as i32) - get(i as i32 + t.max(1)); s += v * v; i += 2; } vals[k] = s;
            if k > 0 && t <= c0 + r && s < bv { bv = s; bi = t; } }
        let k = (bi - (c0 - r - 1)) as usize;
        let p = bi as f32 + if k > 0 && k < 23 { par(vals[k - 1], vals[k], vals[k + 1]) } else { 0.0 };
        self.f0 = self.sr / p.max(8.0);
    }
}

/// PSOLA : grains de deux périodes replacés à la nouvelle période.
pub struct Psola { sr: f32, inp: Vec<f32>, out: Vec<f32>, t: f64, syn: f64, ana: f64, pub lat: usize, mask: usize }
impl Psola {
    pub fn new(sr: f32) -> Self {
        let n = 16384; let lat = (sr * 0.032) as usize;
        Self { sr, inp: vec![0.0; n], out: vec![0.0; n], t: lat as f64, syn: 0.0, ana: 0.0, lat, mask: n - 1 }
    }
    #[inline] pub fn run(&mut self, x: f32, f0: f32, voiced: bool, ratio: f32, formant: f32) -> f32 {
        let wi = self.t as usize; self.inp[wi & self.mask] = x;
        let to = self.t - self.lat as f64;
        let p = if voiced { (self.sr / f0.max(75.0)) as f64 } else { (self.sr * 0.005) as f64 };
        let ratio = if voiced { ratio.clamp(0.25, 4.0) as f64 } else { 1.0 };
        let fm = if voiced { formant.clamp(0.5, 2.0) as f64 } else { 1.0 };
        if self.syn < to - p * 4.0 { self.syn = to; self.ana = to; }
        while self.syn - p <= to {
            if voiced { if (self.ana - self.syn).abs() > p * 4.0 { self.ana = self.syn; }
                while self.ana < self.syn - p * 0.5 { self.ana += p; } while self.ana > self.syn + p * 0.5 { self.ana -= p; } } else { self.ana = self.syn; }
            let h = p.min((self.t - self.ana - 3.0).max(16.0) / fm); // le grain ne lit jamais dans le futur
            let g = if voiced { (1.0 / ratio).clamp(0.4, 1.25) } else { 1.0 } as f32;
            let c = self.syn; let i0 = (c - h).ceil().max(to.ceil()) as i64; let i1 = (c + h).floor() as i64;
            for i in i0..=i1 {
                let u = (i as f64 - c) / h; let w = 0.5 + 0.5 * (std::f64::consts::PI * u).cos();
                let s = self.ana + (i as f64 - c) * fm; let k = s.floor(); let fr = (s - k) as f32; let k = k as i64;
                if k < 1 { continue; }
                let a = |o: i64| self.inp[((k + o) as usize) & self.mask];
                let (y0, y1, y2, y3) = (a(-1), a(0), a(1), a(2));
                let c1 = 0.5 * (y2 - y0); let c2 = y0 - 2.5 * y1 + 2.0 * y2 - 0.5 * y3; let c3 = 0.5 * (y3 - y0) + 1.5 * (y1 - y2);
                self.out[(i as usize) & self.mask] += (((c3 * fr + c2) * fr + c1) * fr + y1) * w as f32 * g;
            }
            let ps = p / ratio; self.syn += ps;
        }
        let oi = to as usize & self.mask; let y = self.out[oi]; self.out[oi] = 0.0;
        self.t += 1.0; y
    }
}

/// Changement de hauteur pour s'entendre en direct : la voix est relue un peu plus vite ou plus lentement, et la lecture saute d'une période exacte quand elle rattrape le micro ou s'en éloigne trop.
/// Le retard reste entre presque rien et une période de la voix, contre 32 ms pour `Psola`, qui garde mieux les formants et reste celui de la prise.
pub struct Elastique { sr: f32, b: Vec<f32>, w: usize, d: f64, d2: f64, x: f32, dx: f32 }
impl Elastique {
    const MIN: f64 = 4.0;
    pub fn new(sr: f32) -> Self { Self { sr, b: vec![0.0; 8192], w: 0, d: Self::MIN, d2: 0.0, x: 0.0, dx: 0.0 } }
    #[inline] fn a(&self, k: usize) -> f32 { self.b[self.w.wrapping_sub(k) & 8191] }
    #[inline] fn lit(&self, d: f64) -> f32 { let k = d.floor(); let f = (d - k) as f32; let k = k as usize; let (y0, y1, y2, y3) = (self.a(k.wrapping_sub(1)), self.a(k), self.a(k + 1), self.a(k + 2)); let c1 = 0.5 * (y2 - y0); let c2 = y0 - 2.5 * y1 + 2.0 * y2 - 0.5 * y3; let c3 = 0.5 * (y3 - y0) + 1.5 * (y1 - y2); ((c3 * f + c2) * f + c1) * f + y1 }
    /// La période qui raccorde le mieux, autour de celle qui est annoncée.
    fn cale(&self, d: f64, p: f64, sens: f64) -> f64 { let n = (p as usize).clamp(32, 480); let r = (p * 0.06).ceil().clamp(1.0, 24.0) as i64; let base = d.floor() as usize; let (mut m, mut o) = (f32::MAX, p); for j in -r..=r { let q = p.round() + j as f64; let v = base as f64 + sens * q; if v < 1.0 { continue; } let v = v as usize; let mut e = 0.0; let mut k = 0; while k < n { let z = self.a(base + k) - self.a(v + k); e += z * z; k += 2; } if e < m { m = e; o = q; } } o }
    #[inline] pub fn run(&mut self, x: f32, f0: f32, voix: bool, ratio: f32) -> f32 {
        self.w = (self.w + 1) & 8191; self.b[self.w] = x; let p = if voix { self.sr / f0.max(70.0) } else { self.sr * 0.005 } as f64; let v = if voix { 1.0 - ratio.clamp(0.5, 2.0) as f64 } else { 0.0 };
        self.d = (self.d + v).max(1.0); if self.dx > 0.0 { self.d2 = (self.d2 + v).max(1.0); self.x += self.dx; if self.x >= 1.0 { self.d = self.d2; self.x = 0.0; self.dx = 0.0; } }
        else { let f = (p * 0.5).clamp(self.sr as f64 * 0.0015, self.sr as f64 * 0.005); let bas = Self::MIN + f * (-v).max(0.0) + 1.0;
            if self.d < bas && v < 0.0 { self.d2 = self.d + self.cale(self.d, p, 1.0); self.dx = 1.0 / f as f32; }
            else if self.d > bas + p * 1.1 { let q = self.cale(self.d, p, -1.0); if self.d - q >= bas { self.d2 = self.d - q; self.dx = 1.0 / f as f32; } } }
        let y = self.lit(self.d); if self.dx > 0.0 { let g = self.x * self.x * (3.0 - 2.0 * self.x); y + (self.lit(self.d2) - y) * g } else { y }
    }
}

pub const SCALES: [(&str, &str, u16); 12] = [
    ("Chromatique", "Chromatic", 0xFFF), ("Majeure", "Major", 0b101010110101), ("Mineure naturelle", "Natural minor", 0b010110101101),
    ("Mineure harmonique", "Harmonic minor", 0b100110101101), ("Mineure mélodique", "Melodic minor", 0b101010101101), ("Pentatonique majeure", "Major pentatonic", 0b001010010101),
    ("Pentatonique mineure", "Minor pentatonic", 0b010010101001), ("Blues", "Blues", 0b010011101001), ("Dorien", "Dorian", 0b011010101101),
    ("Phrygien", "Phrygian", 0b010110101011), ("Lydien", "Lydian", 0b101011010101), ("Mixolydien", "Mixolydian", 0b011010110101)];

/// Note autorisée la plus proche. `excl` : masque des notes exclues (bit 0 = do).
pub fn snap(n: f32, key: i32, scale: usize, excl: u16) -> f32 {
    let m = SCALES[scale.min(11)].2; let base = n.round() as i32; let mut best = n.round(); let mut bd = f32::MAX;
    for d in -6..=6 { let k = base + d; let deg = (k - key).rem_euclid(12); let pc = k.rem_euclid(12);
        if m >> deg & 1 == 1 && excl >> pc & 1 == 0 { let dd = (k as f32 - n).abs(); if dd < bd { bd = dd; best = k as f32; } } }
    best
}
/// Décale `n` de `deg` degrés dans la gamme.
pub fn degree(n: i32, deg: i32, key: i32, scale: usize) -> i32 {
    let m = SCALES[scale.min(11)].2; let mut k = n; let st = if deg >= 0 { 1 } else { -1 }; let mut left = deg.abs();
    while left > 0 { k += st; if m >> (k - key).rem_euclid(12) & 1 == 1 { left -= 1; } if (k - n).abs() > 48 { break; } }
    k
}

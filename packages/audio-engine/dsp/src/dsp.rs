//! Briques de base : filtres, lignes à retard, enveloppes, FFT, suréchantillonnage.
use std::f32::consts::PI;

pub const BLOCK: usize = 128;

/// 2^x par polynôme (erreur relative < 1e-6) : bien plus rapide que powf en temps réel.
#[inline] pub fn exp2f(x: f32) -> f32 { let x = x.clamp(-120.0, 120.0); let k = x.floor(); let f = x - k; let p = 1.0 + f * (0.693_146_99 + f * (0.240_229_8 + f * (0.055_483_526 + f * (0.009_678_471 + f * (0.001_244_308_6 + f * 0.000_216_906_15))))); p * f32::from_bits((((k as i32) + 127) as u32) << 23) }
/// log2 par développement en atanh (erreur < 1e-5).
#[inline] pub fn log2f(x: f32) -> f32 { let b = x.to_bits(); let mut e = ((b >> 23) as i32 - 127) as f32; let mut m = f32::from_bits((b & 0x7F_FFFF) | 0x3F80_0000); if m > 1.414_213_5 { m *= 0.5; e += 1.0; } let t = (m - 1.0) / (m + 1.0); let q = t * t; e + t * (2.885_390_1 + q * (0.961_796_7 + q * (0.577_078 + q * 0.412_198_6))) }
#[inline] pub fn db(v: f32) -> f32 { exp2f(v * 0.166_096_4) }
#[inline] pub fn to_db(v: f32) -> f32 { 6.020_6 * log2f(v.max(1e-9)) }
#[inline] pub fn lerp(a: f32, b: f32, t: f32) -> f32 { a + (b - a) * t }
/// Coefficient d'un lissage exponentiel de constante `ms`.
#[inline] pub fn coef(ms: f32, sr: f32) -> f32 { if ms <= 0.01 { 0.0 } else { (-1.0 / (ms * 0.001 * sr)).exp() } }
#[inline] pub fn flush(x: f32) -> f32 { if x.abs() < 1e-18 || !x.is_finite() { 0.0 } else { x } }

pub struct Rng(pub u32);
impl Rng {
    #[inline] pub fn next(&mut self) -> f32 {
        self.0 ^= self.0 << 13; self.0 ^= self.0 >> 17; self.0 ^= self.0 << 5;
        (self.0 as f32 / u32::MAX as f32) * 2.0 - 1.0
    }
}

#[derive(Clone, Copy, PartialEq)]
pub enum Bq { Lp, Hp, Bp, Notch, Peak, LowShelf, HighShelf, Ap }

#[derive(Clone, Copy, Default)]
pub struct Biquad { b0: f32, b1: f32, b2: f32, a1: f32, a2: f32, z1: [f32; 2], z2: [f32; 2] }
impl Biquad {
    pub fn new(k: Bq, f: f32, q: f32, g: f32, sr: f32) -> Self { let mut b = Self::default(); b.set(k, f, q, g, sr); b }
    pub fn set(&mut self, k: Bq, f: f32, q: f32, g: f32, sr: f32) {
        let w = 2.0 * PI * (f.clamp(5.0, sr * 0.49)) / sr;
        let (s, c) = w.sin_cos();
        let q = q.max(0.05);
        let al = s / (2.0 * q);
        let a = (10f32).powf(g / 40.0);
        let (b0, b1, b2, a0, a1, a2) = match k {
            Bq::Lp => ((1.0 - c) / 2.0, 1.0 - c, (1.0 - c) / 2.0, 1.0 + al, -2.0 * c, 1.0 - al),
            Bq::Hp => ((1.0 + c) / 2.0, -(1.0 + c), (1.0 + c) / 2.0, 1.0 + al, -2.0 * c, 1.0 - al),
            Bq::Bp => (al, 0.0, -al, 1.0 + al, -2.0 * c, 1.0 - al),
            Bq::Notch => (1.0, -2.0 * c, 1.0, 1.0 + al, -2.0 * c, 1.0 - al),
            Bq::Ap => (1.0 - al, -2.0 * c, 1.0 + al, 1.0 + al, -2.0 * c, 1.0 - al),
            Bq::Peak => (1.0 + al * a, -2.0 * c, 1.0 - al * a, 1.0 + al / a, -2.0 * c, 1.0 - al / a),
            Bq::LowShelf => { let r = 2.0 * a.sqrt() * al;
                (a * ((a + 1.0) - (a - 1.0) * c + r), 2.0 * a * ((a - 1.0) - (a + 1.0) * c), a * ((a + 1.0) - (a - 1.0) * c - r),
                 (a + 1.0) + (a - 1.0) * c + r, -2.0 * ((a - 1.0) + (a + 1.0) * c), (a + 1.0) + (a - 1.0) * c - r) }
            Bq::HighShelf => { let r = 2.0 * a.sqrt() * al;
                (a * ((a + 1.0) + (a - 1.0) * c + r), -2.0 * a * ((a - 1.0) + (a + 1.0) * c), a * ((a + 1.0) + (a - 1.0) * c - r),
                 (a + 1.0) - (a - 1.0) * c + r, 2.0 * ((a - 1.0) - (a + 1.0) * c), (a + 1.0) - (a - 1.0) * c - r) }
        };
        let i = 1.0 / a0;
        self.b0 = b0 * i; self.b1 = b1 * i; self.b2 = b2 * i; self.a1 = a1 * i; self.a2 = a2 * i;
    }
    #[inline] pub fn run(&mut self, x: f32, ch: usize) -> f32 {
        let y = self.b0 * x + self.z1[ch];
        self.z1[ch] = flush(self.b1 * x - self.a1 * y + self.z2[ch]);
        self.z2[ch] = flush(self.b2 * x - self.a2 * y);
        y
    }
    pub fn stereo(&mut self, l: &mut [f32], r: &mut [f32]) {
        for x in l.iter_mut() { *x = self.run(*x, 0); }
        for x in r.iter_mut() { *x = self.run(*x, 1); }
    }
    pub fn reset(&mut self) { self.z1 = [0.0; 2]; self.z2 = [0.0; 2]; }
}

/// Passe-bas/passe-haut du 1er ordre.
#[derive(Clone, Copy, Default)]
pub struct OnePole { pub a: f32, pub z: f32 }
impl OnePole {
    pub fn set(&mut self, f: f32, sr: f32) { self.a = 1.0 - (-2.0 * PI * f.clamp(1.0, sr * 0.49) / sr).exp(); }
    #[inline] pub fn lp(&mut self, x: f32) -> f32 { self.z = flush(self.z + self.a * (x - self.z)); self.z }
    #[inline] pub fn hp(&mut self, x: f32) -> f32 { x - self.lp(x) }
}

/// Filtre à variable d'état (TPT), stable en modulation rapide.
#[derive(Clone, Copy, Default)]
pub struct Svf { g: f32, k: f32, a1: f32, a2: f32, a3: f32, s1: f32, s2: f32 }
impl Svf {
    #[inline] pub fn set(&mut self, f: f32, q: f32, sr: f32) {
        self.g = (PI * f.clamp(10.0, sr * 0.45) / sr).tan(); self.k = 1.0 / q.max(0.3);
        self.a1 = 1.0 / (1.0 + self.g * (self.g + self.k)); self.a2 = self.g * self.a1; self.a3 = self.g * self.a2;
    }
    /// Renvoie (passe-bas, passe-bande, passe-haut).
    #[inline] pub fn run(&mut self, x: f32) -> (f32, f32, f32) {
        let v3 = x - self.s2;
        let v1 = self.a1 * self.s1 + self.a2 * v3;
        let v2 = self.s2 + self.a2 * self.s1 + self.a3 * v3;
        self.s1 = flush(2.0 * v1 - self.s1); self.s2 = flush(2.0 * v2 - self.s2);
        (v2, v1, x - self.k * v1 - v2)
    }
}

pub struct Delay { pub buf: Vec<f32>, pub w: usize, pub mask: usize }
impl Delay {
    pub fn new(n: usize) -> Self { let n = (n + 8).next_power_of_two(); Self { buf: vec![0.0; n], w: 0, mask: n - 1 } }
    #[inline] pub fn push(&mut self, x: f32) { self.w = (self.w + 1) & self.mask; self.buf[self.w] = x; }
    /// d = 0 : dernier échantillon écrit.
    #[inline] pub fn at(&self, d: usize) -> f32 { self.buf[(self.w + self.buf.len() - d.min(self.mask)) & self.mask] }
    #[inline] pub fn read(&self, d: f32) -> f32 {
        let d = d.clamp(0.0, (self.mask - 4) as f32); let i = d as usize; let f = d - i as f32;
        let (y0, y1, y2, y3) = (self.at(if i > 0 { i - 1 } else { 0 }), self.at(i), self.at(i + 1), self.at(i + 2));
        let c1 = 0.5 * (y2 - y0); let c2 = y0 - 2.5 * y1 + 2.0 * y2 - 0.5 * y3; let c3 = 0.5 * (y3 - y0) + 1.5 * (y1 - y2);
        ((c3 * f + c2) * f + c1) * f + y1
    }
    pub fn clear(&mut self) { self.buf.iter_mut().for_each(|x| *x = 0.0); }
}

/// Suiveur d'enveloppe attaque/relâchement.
#[derive(Clone, Copy, Default)]
pub struct Env { pub at: f32, pub rl: f32, pub y: f32 }
impl Env {
    pub fn set(&mut self, a: f32, r: f32, sr: f32) { self.at = coef(a, sr); self.rl = coef(r, sr); }
    #[inline] pub fn run(&mut self, x: f32) -> f32 { let c = if x > self.y { self.at } else { self.rl }; self.y = flush(x + c * (self.y - x)); self.y }
}

#[derive(Clone, Copy, Default)]
pub struct Lfo { pub ph: f32 }
impl Lfo {
    #[inline] pub fn step(&mut self, hz: f32, sr: f32) -> f32 { self.ph += hz / sr; if self.ph >= 1.0 { self.ph -= self.ph.floor(); } self.ph }
}
/// sin(2πp) par polynôme (erreur < 1e-5).
#[inline] pub fn sin1(p: f32) -> f32 { let mut x = p - (p + 0.5).floor(); if x > 0.25 { x = 0.5 - x; } else if x < -0.25 { x = -0.5 - x; } let q = x * x; x * (6.283_185_2 + q * (-41.341_655 + q * (81.600_998 + q * (-76.549_643 + q * 39.535_702)))) }

/// FFT radix-2 en place.
pub struct Fft { pub n: usize, cos: Vec<f32>, sin: Vec<f32>, rev: Vec<u32> }
impl Fft {
    pub fn new(n: usize) -> Self {
        let bits = n.trailing_zeros();
        Self { n, cos: (0..n / 2).map(|i| (2.0 * PI * i as f32 / n as f32).cos()).collect(),
            sin: (0..n / 2).map(|i| (2.0 * PI * i as f32 / n as f32).sin()).collect(),
            rev: (0..n as u32).map(|i| if bits == 0 { 0 } else { i.reverse_bits() >> (32 - bits) }).collect() }
    }
    pub fn run(&self, re: &mut [f32], im: &mut [f32], inv: bool) {
        let n = self.n;
        for i in 0..n { let j = self.rev[i] as usize; if j > i { re.swap(i, j); im.swap(i, j); } }
        let sg = if inv { 1.0 } else { -1.0 };
        let mut len = 2;
        while len <= n {
            let h = len / 2; let st = n / len;
            let mut i = 0;
            while i < n {
                let (r0, r1) = re[i..i + len].split_at_mut(h);
                let (i0, i1) = im[i..i + len].split_at_mut(h);
                for k in 0..h {
                    let (c, s) = (self.cos[k * st], sg * self.sin[k * st]);
                    let tr = r1[k] * c - i1[k] * s; let ti = r1[k] * s + i1[k] * c;
                    r1[k] = r0[k] - tr; i1[k] = i0[k] - ti; r0[k] += tr; i0[k] += ti;
                }
                i += len;
            }
            len <<= 1;
        }
        if inv { let k = 1.0 / n as f32; for x in re.iter_mut() { *x *= k; } for x in im.iter_mut() { *x *= k; } }
    }
}

/// Suréchantillonnage x4 à phase linéaire (latence totale : 8 échantillons).
const OSN: usize = 33;
pub struct Over { h: [f32; OSN], up: [f32; 9], dn: [f32; OSN], di: usize }
impl Over {
    pub fn new() -> Self {
        let mut h = [0.0; OSN]; let mut s = 0.0;
        for i in 0..OSN {
            let x = i as f32 - 16.0; let fc = 0.115;
            let sinc = if x == 0.0 { 2.0 * fc } else { (2.0 * PI * fc * x).sin() / (PI * x) };
            let w = 0.42 + 0.5 * (PI * x / 16.5).cos() + 0.08 * (2.0 * PI * x / 16.5).cos();
            h[i] = sinc * w; s += h[i];
        }
        for x in h.iter_mut() { *x /= s; }
        Self { h, up: [0.0; 9], dn: [0.0; OSN], di: 0 }
    }
    #[inline] pub fn run<F: FnMut(f32) -> f32>(&mut self, x: f32, mut f: F) -> f32 {
        for i in (1..9).rev() { self.up[i] = self.up[i - 1]; }
        self.up[0] = x;
        for p in 0..4 {
            let mut y = 0.0; let mut k = p; let mut j = 0;
            while k < OSN { y += self.h[k] * self.up[j]; k += 4; j += 1; }
            let y = f(y * 4.0);
            self.di = if self.di == 0 { OSN - 1 } else { self.di - 1 };
            self.dn[self.di] = if y.is_finite() { y } else { 0.0 };
        }
        // Instant de sortie calé sur la phase 0 : 3 échantillons x4 plus tôt.
        let mut o = 0.0; let mut j = self.di + 3; if j >= OSN { j -= OSN; }
        for k in 0..OSN - 3 { o += self.h[k] * self.dn[j]; j += 1; if j == OSN { j = 0; } }
        o
    }
}

/// Convolution partitionnée par blocs de 128, sans latence ajoutée.
pub struct Conv { pub fft: Fft, pub hr: Vec<Vec<f32>>, pub hi: Vec<Vec<f32>>, xr: Vec<Vec<f32>>, xi: Vec<Vec<f32>>, pos: usize, prev: Vec<f32>, re: Vec<f32>, im: Vec<f32>, ar: Vec<f32>, ai: Vec<f32> }
impl Conv {
    pub fn new(ir: &[f32]) -> Self {
        let n = 2 * BLOCK; let fft = Fft::new(n); let parts = (ir.len() + BLOCK - 1) / BLOCK;
        let (mut hr, mut hi) = (vec![], vec![]);
        for p in 0..parts.max(1) {
            let (mut re, mut im) = (vec![0.0; n], vec![0.0; n]);
            for i in 0..BLOCK { if let Some(v) = ir.get(p * BLOCK + i) { re[i] = *v; } }
            fft.run(&mut re, &mut im, false); re.truncate(BLOCK + 1); im.truncate(BLOCK + 1); hr.push(re); hi.push(im);
        }
        let z = || vec![vec![0.0; BLOCK + 1]; parts.max(1)];
        Self { fft, hr, hi, xr: z(), xi: z(), pos: 0, prev: vec![0.0; BLOCK], re: vec![0.0; n], im: vec![0.0; n], ar: vec![0.0; n], ai: vec![0.0; n] }
    }
    pub fn run(&mut self, x: &mut [f32]) {
        let n = 2 * BLOCK; if x.len() != BLOCK { return; }
        self.re[..BLOCK].copy_from_slice(&self.prev); self.re[BLOCK..].copy_from_slice(x); self.im.fill(0.0);
        self.prev.copy_from_slice(x);
        self.fft.run(&mut self.re, &mut self.im, false);
        let np = self.hr.len(); self.pos = if self.pos == 0 { np - 1 } else { self.pos - 1 };
        self.xr[self.pos].copy_from_slice(&self.re[..BLOCK + 1]); self.xi[self.pos].copy_from_slice(&self.im[..BLOCK + 1]);
        self.ar.fill(0.0); self.ai.fill(0.0);
        for p in 0..np {
            let q = (self.pos + p) % np;
            let (hr, hi, xr, xi) = (&self.hr[p][..BLOCK + 1], &self.hi[p][..BLOCK + 1], &self.xr[q][..BLOCK + 1], &self.xi[q][..BLOCK + 1]);
            let (ar, ai) = (&mut self.ar[..BLOCK + 1], &mut self.ai[..BLOCK + 1]);
            for k in 0..BLOCK + 1 { ar[k] += hr[k] * xr[k] - hi[k] * xi[k]; ai[k] += hr[k] * xi[k] + hi[k] * xr[k]; }
        }
        for k in 1..BLOCK { self.ar[n - k] = self.ar[k]; self.ai[n - k] = -self.ai[k]; }
        self.fft.run(&mut self.ar, &mut self.ai, true);
        x.copy_from_slice(&self.ar[BLOCK..]);
    }
}

/// Cadre STFT (fenêtre de Hann racine, recouvrement 75 %). Latence = N.
pub struct Stft { pub n: usize, pub hop: usize, fft: Fft, win: Vec<f32>, inp: Vec<f32>, out: Vec<f32>, i: usize, c: usize, re: Vec<f32>, im: Vec<f32> }
impl Stft {
    pub fn new(n: usize) -> Self {
        Self { n, hop: n / 4, fft: Fft::new(n), win: (0..n).map(|i| (0.5 - 0.5 * (2.0 * PI * i as f32 / n as f32).cos()).sqrt()).collect(),
            inp: vec![0.0; n], out: vec![0.0; n], i: 0, c: 0, re: vec![0.0; n], im: vec![0.0; n] }
    }
    /// `f` reçoit les n/2+1 premières raies (réel, imaginaire) à modifier.
    #[inline] pub fn run<F: FnMut(&mut [f32], &mut [f32])>(&mut self, x: f32, mut f: F) -> f32 {
        let n = self.n;
        self.inp[self.i] = x; let y = self.out[self.i]; self.out[self.i] = 0.0;
        self.i = (self.i + 1) & (n - 1); self.c += 1;
        if self.c == self.hop {
            self.c = 0;
            for k in 0..n { self.re[k] = self.inp[(self.i + k) & (n - 1)] * self.win[k]; self.im[k] = 0.0; }
            self.fft.run(&mut self.re, &mut self.im, false);
            f(&mut self.re[..n / 2 + 1], &mut self.im[..n / 2 + 1]);
            self.im[0] = 0.0; self.im[n / 2] = 0.0;
            for k in 1..n / 2 { self.re[n - k] = self.re[k]; self.im[n - k] = -self.im[k]; }
            self.fft.run(&mut self.re, &mut self.im, true);
            for k in 0..n { let v = self.re[k] * self.win[k] * 0.5; self.out[(self.i + k) & (n - 1)] += if v.is_finite() { v } else { 0.0 }; }
        }
        y
    }
}

/// Retard variable à deux têtes : transposition polyphonique temps réel.
pub struct Grain { d: Delay, ph: f32, win: f32 }
impl Grain {
    pub fn new(sr: f32) -> Self { let w = 0.06 * sr; Self { d: Delay::new(w as usize * 2), ph: 0.0, win: w } }
    #[inline] pub fn run(&mut self, x: f32, ratio: f32) -> f32 {
        self.d.push(x);
        self.ph += (1.0 - ratio) / self.win; self.ph -= self.ph.floor();
        let p2 = (self.ph + 0.5).fract();
        let g = |p: f32| { let s = (PI * p).sin(); s * s };
        self.d.read(self.ph * self.win + 2.0) * g(self.ph) + self.d.read(p2 * self.win + 2.0) * g(p2)
    }
}

//! Du micro à la sortie : deux cartes ont deux horloges. L'entrée passe par un anneau, puis un rééchantillonneur qui suit très lentement l'écart, pour ne jamais manquer de son ni prendre du retard.
use std::{cell::UnsafeCell, sync::atomic::{AtomicUsize, Ordering::{Acquire, Relaxed, Release}}};
const N: usize = 1 << 15; const T: usize = 32; const PH: usize = 256;

/// Un fil écrit, un autre lit, sans attente ni verrou.
pub struct Anneau { d: Box<[UnsafeCell<[f32; 2]>]>, w: AtomicUsize, r: AtomicUsize }
unsafe impl Sync for Anneau {} unsafe impl Send for Anneau {}
impl Default for Anneau { fn default() -> Self { Self { d: (0..N).map(|_| UnsafeCell::new([0.0; 2])).collect(), w: AtomicUsize::new(0), r: AtomicUsize::new(0) } } }
impl Anneau {
    pub fn plein(&self) -> usize { self.w.load(Acquire).wrapping_sub(self.r.load(Acquire)) }
    /// Côté micro. Si l'anneau est plein, le reste est perdu : la lecture s'est arrêtée.
    pub fn pousse(&self, x: impl Iterator<Item = [f32; 2]>) { let mut w = self.w.load(Relaxed); let r = self.r.load(Acquire); for v in x { if w.wrapping_sub(r) >= N { break; } unsafe { *self.d[w & (N - 1)].get() = v; } w = w.wrapping_add(1); } self.w.store(w, Release); }
    /// Côté sortie : regarde sans prendre, puis avance.
    fn vois(&self, i: usize) -> [f32; 2] { unsafe { *self.d[self.r.load(Relaxed).wrapping_add(i) & (N - 1)].get() } }
    fn avance(&self, n: usize) { self.r.store(self.r.load(Relaxed).wrapping_add(n), Release); }
}
/// Rééchantillonneur (sinus cardinal, 32 points, 256 phases) avec suivi de l'horloge.
pub struct Suivi { t: Vec<[f32; T]>, base: f64, adj: f64, ph: f64, parti: bool, bas: usize, vu: usize, marge: usize, sr: f64, pub trous: u32 }
impl Suivi {
    /// `paquet` : ce que le micro livre d'un coup, en échantillons d'entrée.
    pub fn new(sr_in: f64, sr_out: f64, paquet: usize) -> Self {
        let base = sr_in / sr_out; let fc = (1.0 / base).min(1.0) * 0.96; let c = T as f64 / 2.0; let t = (0..=PH).map(|p| { let mut h = [0f32; T]; let mut s = 0.0; for (i, x) in h.iter_mut().enumerate() { let d = i as f64 - (c - 1.0) - p as f64 / PH as f64; let k = std::f64::consts::PI * d; let v = if d.abs() < 1e-9 { fc } else { (k * fc).sin() / k }; let w = { let q = (d / c).clamp(-1.0, 1.0); 0.42 + 0.5 * (std::f64::consts::PI * q).cos() + 0.08 * (2.0 * std::f64::consts::PI * q).cos() }; *x = (v * w) as f32; s += v * w; } for x in h.iter_mut() { *x /= s as f32; } h }).collect();
        Self { t, base, adj: 0.0, ph: 0.0, parti: false, bas: usize::MAX, vu: 0, marge: (paquet / 4).max(32), sr: sr_in, trous: 0 }
    }
    /// Remplit `l` et `r`. Sans assez de son, donne du silence et garde ensuite un peu plus de marge.
    pub fn prend(&mut self, a: &Anneau, l: &mut [f32], r: &mut [f32], paquet: usize) {
        let n = l.len(); let pas = self.base * (1.0 + self.adj); let faut = (self.ph + pas * n as f64) as usize + T; let la = a.plein();
        if !self.parti { if la < faut + paquet + self.marge { l.fill(0.0); r.fill(0.0); return; } a.avance(la - (faut + self.marge + paquet)); self.parti = true; self.bas = usize::MAX; self.vu = 0; }
        let la = a.plein(); if la < faut { l.fill(0.0); r.fill(0.0); self.trous += 1; self.marge = (self.marge * 3 / 2).min(4096); self.parti = false; return; }
        for i in 0..n { let k = self.ph as usize; let q = (self.ph - k as f64) * PH as f64; let j = q as usize; let f = (q - j as f64) as f32; let (h, g) = (&self.t[j], &self.t[j + 1]); let mut y = [0f32; 2]; for m in 0..T { let c = h[m] + (g[m] - h[m]) * f; let v = a.vois(k + m); y[0] += v[0] * c; y[1] += v[1] * c; } l[i] = y[0]; r[i] = y[1]; self.ph += pas; }
        let k = self.ph as usize; a.avance(k); self.ph -= k as f64; self.bas = self.bas.min(la - k); self.vu += n;
        if self.vu as f64 >= self.sr { let ecart = self.bas as f64 - (T + self.marge) as f64; self.adj = (ecart / self.sr * 0.25).clamp(-0.002, 0.002); if ecart > self.sr * 0.05 { self.parti = false; } self.vu = 0; self.bas = usize::MAX; }
    }
    /// Retard ajouté par ce passage, en secondes.
    pub fn retard(&self, a: &Anneau) -> f64 { (a.plein() as f64 - T as f64 / 2.0).max(0.0) / self.sr }
}
#[cfg(test)] mod tests { use super::*;
    fn passe(sr_in: f64, sr_out: f64, derive: f64) -> (Vec<f32>, u32, f64) { let a = Anneau::default(); let pin = 480; let mut s = Suivi::new(sr_in, sr_out, pin); let (mut out, mut ti, mut dette) = (vec![], 0usize, 0.0); let (mut l, mut r) = ([0f32; 128], [0f32; 128]);
        for _ in 0..(sr_out * 20.0 / 128.0) as usize { dette += 128.0 * sr_in / sr_out * (1.0 + derive); while dette >= pin as f64 { dette -= pin as f64; let t0 = ti; a.pousse((0..pin).map(|i| { let x = (std::f64::consts::TAU * 1000.0 * (t0 + i) as f64 / sr_in).sin() as f32 * 0.5; [x, -x] })); ti += pin; } s.prend(&a, &mut l, &mut r, pin); out.extend_from_slice(&l); } (out, s.trous, s.retard(&a)) }
    fn purete(x: &[f32], sr: f64) -> f64 { let n = 8192; let y = &x[x.len() - n..]; let mut best = 1e9f64; for k in -2500..=2500 { let f = 1000.0 * (1.0 + k as f64 * 1e-6); let (mut c, mut s, mut cc, mut ss, mut cs, mut e) = (0.0, 0.0, 0.0, 0.0, 0.0, 0.0); for (i, v) in y.iter().enumerate() { let p = std::f64::consts::TAU * f * i as f64 / sr; let (a, b, v) = (p.cos(), p.sin(), *v as f64); c += v * a; s += v * b; cc += a * a; ss += b * b; cs += a * b; e += v * v; } let d = cc * ss - cs * cs; let (a, b) = ((c * ss - s * cs) / d, (s * cc - c * cs) / d); let r = e - a * c - b * s; best = best.min(r / e); } 10.0 * best.log10() }
    #[test] fn meme_horloge() { let (o, trous, ret) = passe(48000.0, 48000.0, 0.0); assert_eq!(trous, 0); assert!(purete(&o, 48000.0) < -70.0, "{}", purete(&o, 48000.0)); assert!(ret < 0.02, "{ret}"); }
    #[test] fn autre_frequence() { let (o, trous, _) = passe(44100.0, 48000.0, 0.0); assert_eq!(trous, 0); assert!(purete(&o, 48000.0) < -60.0, "{}", purete(&o, 48000.0)); }
    #[test] fn horloges_qui_derivent() { for d in [2e-4, -2e-4] { let (o, trous, ret) = passe(48000.0, 48000.0, d); assert!(trous <= 1, "{trous}"); assert!(ret < 0.03, "{ret}"); assert!(o[o.len() - 48000..].iter().fold(0f32, |m, x| m.max(x.abs())) > 0.45); } }
}

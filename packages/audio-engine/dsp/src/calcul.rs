//! Produit de matrices, au cœur du réseau de séparation. Les poids sont rangés une fois pour toutes par paquets de 6 lignes ;
//! l'autre côté est recopié par bandes, pour que le calcul reste dans la mémoire la plus rapide du processeur.
const MR: usize = 6; const KC: usize = 384;
/// Vrai si le processeur a les instructions larges (presque tous les PC depuis 2013).
pub fn large() -> bool { #[cfg(target_arch = "x86_64")] { std::is_x86_feature_detected!("avx2") && std::is_x86_feature_detected!("fma") } #[cfg(not(target_arch = "x86_64"))] { false } }
/// e^x, écrit pour que le compilateur vectorise. Précis à 1e-6 près.
#[inline(always)] pub fn ex(x: f32) -> f32 { let x = x.clamp(-80.0, 80.0); let z = x * std::f32::consts::LOG2_E + 12_582_912.0; let r = x - (z - 12_582_912.0) * std::f32::consts::LN_2; let p = 1.0 + r * (1.0 + r * (0.5 + r * (0.166_666_67 + r * (0.041_666_67 + r * (0.008_333_33 + r * 0.001_388_89))))); p * f32::from_bits((z.to_bits() << 23).wrapping_add(0x3f80_0000)) }
#[inline(always)] pub fn sig(x: f32) -> f32 { 1.0 / (1.0 + ex(-x)) }
#[inline(always)] pub fn th(x: f32) -> f32 { 1.0 - 2.0 / (1.0 + ex(2.0 * x)) }
/// GELU exacte (avec la fonction d'erreur, approchée à 1,5e-7 près).
#[inline(always)] pub fn gelu(x: f32) -> f32 { let u = x.abs() * std::f32::consts::FRAC_1_SQRT_2; let t = 1.0 / (1.0 + 0.327_591_1 * u); let q = t * (0.254_829_6 + t * (-0.284_496_74 + t * (1.421_413_7 + t * (-1.453_152 + t * 1.061_405_4)))) * ex(-u * u); if x > 0.0 { x * (1.0 - 0.5 * q) } else { x * 0.5 * q } }
/// Matrice de poids, `m` sorties × `k` entrées.
pub struct Mat { pub m: usize, pub k: usize, p: Vec<f32> }
impl Mat {
    pub fn new(m: usize, k: usize, w: &[f32]) -> Mat { let mut p = vec![0.0; m.div_ceil(MR) * MR * k]; for i in 0..m { for j in 0..k { p[(i / MR * k + j) * MR + i % MR] = w[i * k + j]; } } Mat { m, k, p } }
    /// `o` (m × n) reçoit en plus le produit par une matrice k × n, dont `l` donne chaque ligne.
    #[inline(always)] pub fn mul<'a>(&self, l: impl Fn(usize) -> &'a [f32], n: usize, o: &mut [f32], b: &mut Vec<f32>) { #[cfg(target_arch = "x86_64")] if large() { return self.par::<16>(l, n, o, b, |k, a, b, c| unsafe { avx2(k, a, b, c) }); } self.par::<8>(l, n, o, b, simple) }
    #[inline(always)] fn par<'a, const N: usize>(&self, l: impl Fn(usize) -> &'a [f32], n: usize, o: &mut [f32], b: &mut Vec<f32>, noyau: impl Fn(usize, &[f32], &[f32], &mut [[f32; N]; MR])) {
        let (m, k) = (self.m, self.k); let nb = n.div_ceil(N); let mut k0 = 0; while k0 < k { let kc = (k - k0).min(KC); b.clear(); b.resize(nb * N * kc, 0.0);
            for j in 0..kc { let r = l(k0 + j); for (q, s) in r[..n].chunks(N).enumerate() { b[(q * kc + j) * N..][..s.len()].copy_from_slice(s); } }
            for q in 0..nb { let bp = &b[q * kc * N..][..kc * N]; let c0 = q * N; let w = N.min(n - c0); for i in 0..m.div_ceil(MR) { let mut t = [[0f32; N]; MR]; noyau(kc, &self.p[(i * k + k0) * MR..][..kc * MR], bp, &mut t); for (r, t) in t.iter().enumerate().take(MR.min(m - i * MR)) { for (x, y) in o[(i * MR + r) * n + c0..][..w].iter_mut().zip(t) { *x += y; } } } } k0 += kc; } }
}
fn simple(k: usize, a: &[f32], b: &[f32], c: &mut [[f32; 8]; MR]) { let mut t = [[0f32; 8]; MR]; for (a, b) in a[..k * MR].chunks_exact(MR).zip(b[..k * 8].chunks_exact(8)) { for i in 0..MR { let v = a[i]; for j in 0..8 { t[i][j] += v * b[j]; } } } *c = t; }
#[cfg(target_arch = "x86_64")] #[target_feature(enable = "avx2,fma")] unsafe fn avx2(k: usize, a: &[f32], b: &[f32], c: &mut [[f32; 16]; MR]) { use std::arch::x86_64::*; debug_assert!(a.len() >= k * MR && b.len() >= k * 16); let (mut a, mut b) = (a.as_ptr(), b.as_ptr()); let mut t = [_mm256_setzero_ps(); 12]; for _ in 0..k { let (x, y) = (_mm256_loadu_ps(b), _mm256_loadu_ps(b.add(8))); for i in 0..MR { let v = _mm256_broadcast_ss(&*a.add(i)); t[2 * i] = _mm256_fmadd_ps(v, x, t[2 * i]); t[2 * i + 1] = _mm256_fmadd_ps(v, y, t[2 * i + 1]); } a = a.add(MR); b = b.add(16); } for i in 0..MR { _mm256_storeu_ps(c[i].as_mut_ptr(), t[2 * i]); _mm256_storeu_ps(c[i].as_mut_ptr().add(8), t[2 * i + 1]); } }
#[cfg(test)] mod tests { use super::*;
    #[test] fn fonctions() { for i in -400..400 { let x = i as f32 * 0.1; assert!((ex(x) / x.exp() - 1.0).abs() < 3e-6, "{x}"); assert!((th(x) - x.tanh()).abs() < 1e-6); } for (x, y) in [(-3.0, -0.004_049_694), (-1.0, -0.158_655_25), (0.0, 0.0), (0.5, 0.345_731_23), (2.0, 1.954_499_7)] { assert!((gelu(x) - y).abs() < 1e-6, "{x} {}", gelu(x)); } }
    #[test] fn produit() { for (m, k, n) in [(1, 1, 1), (7, 5, 33), (13, 800, 19), (6, 384, 16)] { let f = |i: usize| ((i * 7919) % 101) as f32 * 0.02 - 1.0; let a: Vec<f32> = (0..m * k).map(f).collect(); let x: Vec<f32> = (0..k * n).map(|i| f(i + 5)).collect(); let w = Mat::new(m, k, &a); for v in 0..2 { let mut o = vec![1.0; m * n]; let mut b = vec![]; if v == 0 { w.mul(|j| &x[j * n..][..n], n, &mut o, &mut b); } else { w.par::<8>(|j| &x[j * n..][..n], n, &mut o, &mut b, simple); } for i in 0..m { for j in 0..n { let r: f32 = 1.0 + (0..k).map(|q| a[i * k + q] * x[q * n + j]).sum::<f32>(); assert!((o[i * n + j] - r).abs() < 2e-3, "{m} {k} {n} {i} {j} : {} au lieu de {r}", o[i * n + j]); } } } } }
}

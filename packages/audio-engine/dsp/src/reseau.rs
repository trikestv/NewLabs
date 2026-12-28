//! Second réseau d'accords : convolutions puis mémoire dans les deux sens (ISMIR 2019, Music X Lab, licence MIT, voir LICENSES.md).
//! Il écoute 36 raies par octave, une image toutes les 23 ms, et décrit l'accord par morceaux : fondamentale et triade, septième, sixte.
use crate::calcul::{ex, sig, th};
/// Images d'une fenêtre (23 s, la durée sur laquelle il a appris), raies du spectre, sorties gardées par image.
pub const FEN: usize = 1000; pub const RAIES: usize = 252; pub const SORT: usize = 80;
const M: usize = 96; const E: usize = 240; const S: usize = 100;
struct Conv { w: Vec<f32>, b: Vec<f32>, ci: usize, bord: bool }
/// `P` positions voisines, 8 sorties à la fois : la somme reste dans les registres du processeur.
#[inline(always)] fn noyau<const P: usize>(r: [&[f32]; 3], ci: usize, w: &[f32]) -> [[f32; 8]; P] { let mut a = [[0f32; 8]; P]; let n = 3 * ci; for d in 0..3 { let s: [&[f32]; P] = std::array::from_fn(|p| &r[d][p * ci..p * ci + n]); for (k, w) in w[d * n * 8..(d + 1) * n * 8].chunks_exact(8).enumerate() { for p in 0..P { let v = s[p][k]; for c in 0..8 { a[p][c] += v * w[c]; } } } } a }
impl Conv {
    /// `x` : images × raies × canaux. Puis chaque canal est centré et réduit sur la fenêtre, et passe par SELU.
    fn run(&self, x: &[f32], t: usize, f: &mut usize) -> Vec<f32> {
        let (ci, co) = (self.ci, self.b.len()); let m = self.bord as usize; let pf = *f + 2 * m; let fo = pf - 2; let mut p = vec![0.0; (t + 2) * pf * ci]; for i in 0..t { p[((i + 1) * pf + m) * ci..][..*f * ci].copy_from_slice(&x[i * *f * ci..][..*f * ci]); }
        let mut y = vec![0.0; t * fo * co]; for i in 0..t { let o = &mut y[i * fo * co..][..fo * co]; for g in 0..co / 8 { let w = &self.w[g * 72 * ci..][..72 * ci]; let mut q = 0; while q < fo { let r = [0, 1, 2].map(|d| &p[((i + d) * pf + q) * ci..(i + d + 1) * pf * ci]); if q + 4 <= fo { for (k, a) in noyau::<4>(r, ci, w).iter().enumerate() { o[(q + k) * co + g * 8..][..8].copy_from_slice(a); } q += 4; } else { o[q * co + g * 8..][..8].copy_from_slice(&noyau::<1>(r, ci, w)[0]); q += 1; } } } }
        let n = (t * fo) as f32; let mut mo = vec![0f32; co]; let mut va = vec![0f32; co]; for l in y.chunks_exact(fo * co) { let mut s = vec![0f32; co]; for r in l.chunks_exact(co) { for (a, b) in s.iter_mut().zip(r) { *a += b; } } for (a, b) in mo.iter_mut().zip(&s) { *a += b / n; } } for l in y.chunks_exact(fo * co) { let mut s = vec![0f32; co]; for r in l.chunks_exact(co) { for ((a, b), m) in s.iter_mut().zip(r).zip(&mo) { *a += (b - m) * (b - m); } } for (a, b) in va.iter_mut().zip(&s) { *a += b / n; } } for v in &mut va { *v = 1.0 / (*v + 1e-5).sqrt(); }
        for r in y.chunks_exact_mut(co) { for ((v, m), s) in r.iter_mut().zip(&mo).zip(&va) { let u = (*v - m) * s; let n = 1.758_099_3 * (ex(u.min(0.0)) - 1.0); *v = if u > 0.0 { 1.050_701 * u } else { n }; } } *f = fo; y
    }
}
fn reduit(x: &[f32], t: usize, f: &mut usize, k: usize) -> Vec<f32> { let c = x.len() / t / *f; let fo = *f / k; let mut y = vec![f32::MIN; t * fo * c]; for i in 0..t { for q in 0..fo * k { let (a, b) = (&x[(i * *f + q) * c..][..c], &mut y[(i * fo + q / k) * c..][..c]); for (u, v) in b.iter_mut().zip(a) { *u = u.max(*v); } } } *f = fo; y }
/// Mémoire à portes : à chaque image, elle garde ou oublie ce qu'elle a entendu avant (ou après, dans l'autre sens).
struct Mem { w: Vec<f32>, b: Vec<f32> }
impl Mem { fn run(&self, x: &[f32], t: usize, envers: bool, y: &mut [f32], pos: usize) { let (mut h, mut c) = ([0f32; M], [0f32; M]); for i in 0..t { let i = if envers { t - 1 - i } else { i }; let mut g: [f32; 4 * M] = self.b[..].try_into().unwrap(); for (k, v) in x[i * E..][..E].iter().chain(h.iter()).enumerate() { for (a, w) in g.iter_mut().zip(&self.w[k * 4 * M..][..4 * M]) { *a += v * w; } }
    for k in 0..M { let s = sig; c[k] = s(g[M + k]) * c[k] + s(g[k]) * th(g[2 * M + k]); h[k] = s(g[3 * M + k]) * th(c[k]); } y[i * 2 * M + pos..][..M].copy_from_slice(&h); } } }
pub struct Lvc { c: Vec<Conv>, m: [Mem; 2], w: Vec<f32>, b: Vec<f32> }
const COU: [(usize, usize, bool); 10] = [(1, 16, true), (16, 16, true), (16, 16, true), (16, 32, true), (32, 32, true), (32, 32, true), (32, 64, true), (64, 64, true), (64, 80, false), (80, 80, false)];
impl Lvc {
    /// Nombre de poids d'un réseau.
    pub fn taille() -> usize { COU.iter().map(|(i, o, _)| 9 * i * o + o).sum::<usize>() + 2 * (4 * M * (E + M) + 4 * M) + S * 2 * M + S }
    pub fn new(p: &[f32]) -> Lvc { let mut p = p; let mut g = |n: usize| { let (a, b) = p.split_at(n); p = b; a };
        let c = COU.iter().map(|&(ci, co, bord)| { let s = g(9 * ci * co); let mut w = vec![0.0; 9 * ci * co]; for o in 0..co { for i in 0..ci { for k in 0..9 { w[(o / 8 * 9 * ci + k * ci + i) * 8 + o % 8] = s[(o * ci + i) * 9 + k]; } } } Conv { w, b: g(co).to_vec(), ci, bord } }).collect();
        let mut me = || { let s = g(4 * M * (E + M)); let mut w = vec![0.0; s.len()]; for o in 0..4 * M { for i in 0..E + M { w[i * 4 * M + o] = s[o * (E + M) + i]; } } Mem { w, b: g(4 * M).to_vec() } }; let m = [me(), me()]; let s = g(S * 2 * M); let mut w = vec![0.0; s.len()]; for o in 0..S { for i in 0..2 * M { w[i * S + o] = s[o * 2 * M + i]; } } Lvc { c, m, w, b: g(S).to_vec() } }
    /// Images × 252 raies → images × 80 : 73 triades (rien, puis 6 types × 12 notes), 4 septièmes, 3 sixtes.
    pub fn run(&self, x: &[f32]) -> Vec<f32> {
        let t = x.len() / RAIES; let mut f = RAIES; let mut y = x.to_vec(); for (k, c) in self.c.iter().enumerate() { y = c.run(&y, t, &mut f); if k == 2 || k == 5 { y = reduit(&y, t, &mut f, 3); } if k == 7 { y = reduit(&y, t, &mut f, 4); } }
        let mut e = vec![0.0; t * E]; for i in 0..t { for q in 0..3 { for k in 0..80 { e[i * E + k * 3 + q] = y[(i * 3 + q) * 80 + k]; } } } let mut h = vec![0.0; t * 2 * M]; self.m[0].run(&e, t, false, &mut h, 0); self.m[1].run(&e, t, true, &mut h, M);
        let mut o = Vec::with_capacity(t * SORT); for i in 0..t { let mut r: [f32; S] = self.b[..].try_into().unwrap(); for (v, w) in h[i * 2 * M..][..2 * M].iter().zip(self.w.chunks_exact(S)) { for (a, b) in r.iter_mut().zip(w) { *a += v * b; } } for (a, b) in [(0, 73), (86, 90), (97, 100)] { let r = &r[a..b]; let m = r.iter().cloned().fold(f32::MIN, f32::max); let z: f32 = r.iter().map(|v| (v - m).exp()).sum(); o.extend(r.iter().map(|v| (v - m).exp() / z)); } } o
    }
}

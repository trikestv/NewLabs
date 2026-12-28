//! Séparation : voix, batterie, basse et reste. Le réseau est SCNet (« Sparse Compression Network », licence MIT, voir LICENSES.md), réécrit ici :
//! le même code tourne dans le navigateur, sur téléphone et dans l'application Windows, sans module externe.
//! Il regarde 11 s de spectre à la fois. Les graves gardent toutes leurs raies, les aigus sont résumés ; six étages de mémoire relient ensuite les raies entre elles, puis les instants entre eux.
use crate::{calcul::*, dsp::Fft};
/// Échantillons d'une fenêtre (44 100 Hz), images de son spectre, raies.
pub const FEN: usize = 475 * HOP; const T: usize = 476; const HOP: usize = 1024; const NF: usize = 4096; const RAIES: usize = 2049; const T2: usize = T / 2 + 1;
/// Pistes rendues, dans l'ordre.
pub const PISTES: [&str; 4] = ["drums", "bass", "other", "vocals"];
/// Un son vu par le réseau : raies × canaux × instants.
struct Bloc { f: usize, c: usize, t: usize, v: Vec<f32> }
impl Bloc { fn new(f: usize, c: usize, t: usize) -> Bloc { Bloc { f, c, t, v: vec![0.0; f * c * t] } } #[inline(always)] fn raie(&self, f: usize) -> &[f32] { &self.v[f * self.c * self.t..][..self.c * self.t] } #[inline(always)] fn raie_mut(&mut self, f: usize) -> &mut [f32] { let n = self.c * self.t; &mut self.v[f * n..][..n] } }
struct Lin { w: Mat, b: Vec<f32> }
impl Lin { /// `o` = poids × entrée + décalage.
    #[inline(always)] fn run<'a>(&self, l: impl Fn(usize) -> &'a [f32], n: usize, o: &mut [f32], b: &mut Vec<f32>) { for (r, b) in o.chunks_exact_mut(n).zip(&self.b) { r.fill(*b); } self.w.mul(l, n, o, b); } }
struct Norm { g: Vec<f32>, b: Vec<f32> }
impl Norm { /// Centre et réduit tout le bloc (`c` lignes), puis règle chaque ligne.
    #[inline(always)] fn run(&self, x: &mut [f32]) { let (m, s) = stats(x); let s = 1.0 / (s * s + 1e-5).sqrt(); let l = x.len() / self.g.len(); for ((r, g), b) in x.chunks_exact_mut(l).zip(&self.g).zip(&self.b) { let (g, b) = (g * s, b - m * g * s); for v in r { *v = *v * g + b; } } } }
/// Moyenne et écart-type (population), somme par paquets pour rester précis.
#[inline(always)] fn stats(x: &[f32]) -> (f32, f32) { let mut s = 0f64; for c in x.chunks(4096) { let mut a = [0f32; 16]; let q = c.chunks_exact(16); let r: f32 = q.remainder().iter().sum(); for c in q { for i in 0..16 { a[i] += c[i]; } } s += (a.iter().sum::<f32>() + r) as f64; } let m = (s / x.len() as f64) as f32; let mut s = 0f64; for c in x.chunks(4096) { let mut a = [0f32; 16]; let q = c.chunks_exact(16); let r: f32 = q.remainder().iter().map(|v| (v - m) * (v - m)).sum(); for c in q { for i in 0..16 { let d = c[i] - m; a[i] += d * d; } } s += (a.iter().sum::<f32>() + r) as f64; } (m, (s / x.len() as f64).sqrt() as f32) }
/// Bandes grave, moyenne et aiguë : part des raies, pas, taille du regard.
const PAS: [usize; 3] = [1, 4, 16]; const VUE: [usize; 3] = [3, 4, 16];
struct Module { n1: Norm, c1: Lin, dw: Vec<f32>, db: Vec<f32>, n2: Norm, c2: Lin }
impl Module { /// Regard court dans le temps, sur une raie : ajoute sa retouche à `x` (canaux × instants).
    #[inline(always)] fn run(&self, x: &mut [f32], t: usize, m: &mut Mem) { let c = self.n1.g.len(); let h = self.n2.g.len(); m.a.clear(); m.a.extend_from_slice(x); self.n1.run(&mut m.a); marge(&m.a, c, t, &mut m.p); m.q.resize(2 * h * t, 0.0); let p = &m.p; let u = t + 2; self.c1.run(|k| &p[(k % c) * u + k / c..][..t], t, &mut m.q, &mut m.b);
        let (a, g) = m.q.split_at_mut(h * t); for (a, g) in a.iter_mut().zip(g.iter()) { *a *= sig(*g); } marge(&m.q[..h * t], h, t, &mut m.p); m.q.truncate(h * t); for i in 0..h { let w = &self.dw[i * 3..][..3]; let b = self.db[i]; let p = &m.p[i * u..][..u]; for ((o, x), (y, z)) in m.q[i * t..][..t].iter_mut().zip(p).zip(p[1..].iter().zip(&p[2..])) { *o = x * w[0] + y * w[1] + z * w[2] + b; } }
        self.n2.run(&mut m.q); for v in &mut m.q { *v *= sig(*v); } m.a.resize(c * t, 0.0); let q = &m.q; self.c2.run(|k| &q[k * t..][..t], t, &mut m.a, &mut m.b); for (x, y) in x.iter_mut().zip(&m.a) { *x += y; } } }
/// Une colonne vide de chaque côté du temps.
#[inline(always)] fn marge(x: &[f32], c: usize, t: usize, p: &mut Vec<f32>) { p.clear(); p.resize(c * (t + 2), 0.0); for (a, b) in p.chunks_exact_mut(t + 2).zip(x.chunks_exact(t)) { a[1..t + 1].copy_from_slice(b); } }
/// Brouillons réutilisés d'un calcul à l'autre.
#[derive(Default)] struct Mem { a: Vec<f32>, p: Vec<f32>, q: Vec<f32>, b: Vec<f32> }
struct Conv2 { l: Lin }
impl Conv2 { /// Regard 3 × 3 (raies × instants).
    #[inline(always)] fn run(&self, x: &Bloc, m: &mut Mem) -> Bloc { let (c, t, u) = (x.c, x.t, x.t + 2); let mut o = Bloc::new(x.f, self.l.b.len(), t); let n = c * u; m.p.clear(); m.p.resize((x.f + 2) * n, 0.0); for f in 0..x.f { for (a, b) in m.p[(f + 1) * n..][..n].chunks_exact_mut(u).zip(x.raie(f).chunks_exact(t)) { a[1..t + 1].copy_from_slice(b); } } let p = &m.p; for f in 0..x.f { self.l.run(|k| { let (d, i) = (k / c, k % c); &p[(f + d / 3) * n + i * u + d % 3..][..t] }, t, o.raie_mut(f), &mut m.b); } o } }
struct Enc { sd: Vec<Lin>, mo: Vec<Vec<Module>>, gc: Conv2 }
struct Dec { fu: Conv2, su: Vec<Lin> }
/// Un étage de mémoire : le long des raies ou du temps, dans les deux sens.
struct Voie { n: Norm, l: [Lin; 2], d: Lin }
struct Etage { raies: Voie, temps: Voie }
/// Une fenêtre en cours de calcul, étape par étape : l'appli peut montrer l'avancement et s'arrêter en route.
pub struct Passe { x: Bloc, pile: Vec<(Bloc, [usize; 3], usize)>, fait: usize, mo: f32, sd: f32 }
pub const ETAPES: usize = 12;
pub struct Scn { sr: [f64; 2], enc: Vec<Enc>, et: Vec<Etage>, dec: Vec<Dec>, avant: [Mat; 2], retour: [Mat; 2], fft: Fft }
impl Voie {
    /// `x` : pas × canaux × colonnes. Les colonnes avancent ensemble, c'est ce qui rend le calcul rapide.
    #[inline(always)] fn run(&self, x: &mut [f32], pas: usize, c: usize, n: usize, m: &mut Mem) {
        let s = c * n; let mut y = x.to_vec(); { // La norme porte sur tout le bloc, réglage par canal.
            let (mo, sd) = stats(&y); let sd = 1.0 / (sd * sd + 1e-5).sqrt(); for b in y.chunks_exact_mut(s) { for ((r, g), b) in b.chunks_exact_mut(n).zip(&self.n.g).zip(&self.n.b) { let (g, b) = (g * sd, b - mo * g * sd); for v in r { *v = *v * g + b; } } } }
        let mut h = vec![0f32; pas * 2 * s]; let mut g = vec![0f32; 4 * s]; let mut ce = vec![0f32; s]; let zero = vec![0f32; n];
        for sens in 0..2 { ce.fill(0.0); for q in 0..pas { let i = if sens == 0 { q } else { pas - 1 - q }; let av = if q == 0 { None } else { Some(if sens == 0 { i - 1 } else { i + 1 }) }; { let (y, h, z) = (&y, &h, &zero); self.l[sens].run(|k| if k < c { &y[(i * c + k) * n..][..n] } else if let Some(a) = av { &h[((a * 2 + sens) * c + k - c) * n..][..n] } else { z }, n, &mut g, &mut m.b); }
            let (gi, r) = g.split_at(s); let (gf, r) = r.split_at(s); let (gg, go) = r.split_at(s); let o = &mut h[(i * 2 + sens) * s..][..s]; for k in 0..s { let v = sig(gf[k]) * ce[k] + sig(gi[k]) * th(gg[k]); ce[k] = v; o[k] = sig(go[k]) * th(v); } } }
        g.truncate(s); for i in 0..pas { let h = &h[i * 2 * s..][..2 * s]; self.d.run(|k| &h[k * n..][..n], n, &mut g, &mut m.b); for (a, b) in x[i * s..][..s].iter_mut().zip(&g) { *a += b; } } }
}
/// (a × c × b) → (b × c × a)
#[inline(always)] fn tourne(x: &[f32], a: usize, c: usize, b: usize) -> Vec<f32> { let mut y = vec![0f32; x.len()]; for k in 0..c { for a0 in (0..a).step_by(16) { for b0 in (0..b).step_by(16) { for i in a0..(a0 + 16).min(a) { let r = &x[(i * c + k) * b..][..b]; for j in b0..(b0 + 16).min(b) { y[(j * c + k) * a + i] = r[j]; } } } } } y }
impl Scn {
    /// Lit le fichier fait par `tools/build_scnet.py` : poids sur 8 bits, une échelle par ligne.
    pub fn new(d: &[u8]) -> Option<Scn> {
        if d.len() < 36 || &d[..4] != b"SCN1" { return None; } let mut p = 4; let mut u = || { let v = u32::from_le_bytes(d[p..p + 4].try_into().unwrap()) as usize; p += 4; v }; let di: [usize; 4] = std::array::from_fn(|_| u()); let sr = [u() as f64 / 1000.0, u() as f64 / 1000.0]; let taille = u(); let _ = u(); if d.len() != taille || di.iter().any(|v| *v == 0 || *v > 1024) { return None; }
        let p = std::cell::Cell::new(p); let fl = |n: usize| -> Vec<f32> { let a = p.get(); p.set(a + 4 * n); d[a..a + 4 * n].chunks_exact(4).map(|b| f32::from_le_bytes(b.try_into().unwrap())).collect() };
        let mat = |m: usize, k: usize| { let e = fl(m); let a = p.get(); p.set(a + m * k); let w: Vec<f32> = d[a..a + m * k].iter().enumerate().map(|(i, v)| *v as i8 as f32 * e[i / k]).collect(); Mat::new(m, k, &w) }; let lin = |m: usize, k: usize| { let w = mat(m, k); Lin { w, b: fl(m) } }; let norm = |c: usize| Norm { g: fl(c), b: fl(c) };
        let enc = (0..3).map(|i| { let (a, c) = (di[i], di[i + 1]); let sd = VUE.iter().map(|k| lin(c, k * a)).collect(); let h = c / 4; let mo = (0..3).map(|b| (0..3 - b).map(|_| Module { n1: norm(c), c1: lin(2 * h, 3 * c), dw: fl(3 * h), db: fl(h), n2: norm(h), c2: lin(c, h) }).collect()).collect(); Enc { sd, mo, gc: Conv2 { l: lin(c, 9 * c) } } }).collect();
        let et = (0..6).map(|i| { let c = di[3] * (1 + i % 2); let voie = || Voie { n: norm(c), l: [lin(4 * c, 2 * c), lin(4 * c, 2 * c)], d: lin(c, 2 * c) }; Etage { raies: voie(), temps: voie() } }).collect();
        let dec = (0..3).rev().map(|i| { let c = di[i + 1]; let o = if i == 0 { 16 } else { di[i] }; Dec { fu: Conv2 { l: lin(2 * c, 9 * c) }, su: VUE.iter().map(|k| { let w = mat(k * o, c); Lin { w, b: fl(o) } }).collect() } }).collect(); if p.get() != d.len() { return None; }
        let r = (T as f64).sqrt(); let an = |k: usize, t: usize| std::f64::consts::TAU * ((k * t) % T) as f64 / T as f64; let mk = |m: usize, k: usize, f: &dyn Fn(usize, usize) -> f64| Mat::new(m, k, &(0..m * k).map(|i| f(i / k, i % k) as f32).collect::<Vec<_>>()); let po = |k: usize| if k == 0 || k == T / 2 { 1.0 } else { 2.0 };
        let avant = [mk(T2, T, &|k, t| an(k, t).cos() / r), mk(T2, T, &|k, t| -an(k, t).sin() / r)]; let retour = [mk(T, T2, &|t, k| po(k) * an(k, t).cos() / r), mk(T, T2, &|t, k| -po(k) * an(k, t).sin() / r)];
        Some(Scn { sr, enc, et, dec, avant, retour, fft: Fft::new(NF) })
    }
    fn bandes(&self, f: usize) -> [(usize, usize); 3] { let a = (f as f64 * self.sr[0]).ceil() as usize; let b = (f as f64 * (self.sr[0] + self.sr[1])).ceil() as usize; [(0, a), (a, b), (b, f)] }
    #[inline(always)] fn descend(&self, e: &Enc, x: &Bloc, m: &mut Mem) -> (Bloc, Bloc, [usize; 3]) {
        let (c, t) = (x.c, x.t); let ba = self.bandes(x.f); let mut l = [0; 3]; for b in 0..3 { let n = ba[b].1 - ba[b].0; l[b] = if b == 0 { n } else { n.div_ceil(PAS[b]) }; } let co = e.gc.l.w.k / 9; let mut y = Bloc::new(l.iter().sum(), co, t); let zero = vec![0f32; t]; let mut o = 0;
        for b in 0..3 { let (a, z) = ba[b]; let n = z - a; let g = if b == 0 { 1 } else { (l[b] * PAS[b] - n) / 2 }; for f in 0..l[b] { let r = y.raie_mut(o + f); e.sd[b].run(|k| { let i = (f * PAS[b] + k / c) as i64 - g as i64; if i < 0 || i >= n as i64 { &zero } else { &x.v[((a + i as usize) * c + k % c) * t..][..t] } }, t, r, &mut m.b); for q in &e.mo[b] { q.run(r, t, m); } for v in r.iter_mut() { *v = gelu(*v); } } o += l[b]; }
        (e.gc.run(&y, m), y, l) }
    #[inline(always)] fn monte(&self, d: &Dec, mut x: Bloc, s: Bloc, l: [usize; 3], f: usize, m: &mut Mem) -> Bloc {
        for (a, b) in x.v.iter_mut().zip(&s.v) { *a += b; } drop(s); let y = d.fu.run(&x, m); let (c, t) = (x.c, x.t); drop(x); let co = d.su[0].b.len(); let mut o = Bloc::new(f, co, t); let ba = self.bandes(f); let mut de = 0; let mut g = vec![0f32; c * t];
        for b in 0..3 { let (a, z) = ba[b]; let n = z - a; let tot = (l[b] - 1) * PAS[b] + VUE[b]; let co0 = n.abs_diff(tot) / 2; for i in 0..n { for (r, v) in o.raie_mut(a + i).chunks_exact_mut(t).zip(&d.su[b].b) { r.fill(*v); } } let mut w = vec![0f32; VUE[b] * co * t];
            for i in 0..l[b] { let r = y.raie(de + i); let (p, q) = r.split_at(c * t); for ((g, p), q) in g.iter_mut().zip(p).zip(q) { *g = p * sig(*q); } w.fill(0.0); d.su[b].w.mul(|k| &g[k * t..][..t], t, &mut w, &mut m.b); for j in 0..VUE[b] { let q = (i * PAS[b] + j) as i64 - co0 as i64; if q >= 0 && (q as usize) < n { for (x, y) in o.raie_mut(a + q as usize).iter_mut().zip(&w[j * co * t..]) { *x += y; } } } } de += l[b]; } o }
    /// Spectre d'une fenêtre : gauche réel et imaginaire, puis droite. Centré et réduit, comme le réseau l'a appris.
    #[inline(always)] fn spectre(&self, l: &[f32], r: &[f32]) -> Passe {
        let mut x = Bloc::new(RAIES, 4, T); let (mut re, mut im) = (vec![0f32; NF], vec![0f32; NF]); let p = (NF / 2) as i64; let n = FEN as i64; let g = 0.5 / 64.0;
        for t in 0..T { for i in 0..NF { let mut j = (t * HOP + i) as i64 - p; if j < 0 { j = -j; } else if j >= n { j = 2 * n - 2 - j; } re[i] = l[j as usize]; im[i] = r[j as usize]; } self.fft.run(&mut re, &mut im, false); for k in 0..RAIES { let q = (NF - k) & (NF - 1); let o = k * 4 * T + t; x.v[o] = (re[k] + re[q]) * g; x.v[o + T] = (im[k] - im[q]) * g; x.v[o + 2 * T] = (im[k] + im[q]) * g; x.v[o + 3 * T] = (re[q] - re[k]) * g; } }
        let (mo, sd) = stats(&x.v); let nn = x.v.len() as f32; let sd = sd * (nn / (nn - 1.0)).sqrt(); let s = 1.0 / (sd + 1e-5); for v in &mut x.v { *v = (*v - mo) * s; } Passe { x, pile: vec![], fait: 0, mo, sd } }
    /// Retour au son. Ce réseau travaille sans fenêtre de pondération : quatre images se recouvrent partout, sauf aux deux bouts.
    #[inline(always)] fn son(&self, p: &Passe) -> Vec<f32> { let (y, mo, sd) = (&p.x, p.mo, p.sd); let mut o = vec![0f32; 8 * FEN]; let mut a = vec![0f32; FEN + NF]; let mut b = a.clone(); let (mut re, mut im) = (vec![0f32; NF], vec![0f32; NF]);
        for k in 0..4 { a.fill(0.0); b.fill(0.0); for t in 0..T { re.fill(0.0); im.fill(0.0); for q in 0..RAIES { let z = |c: usize| y.v[(q * 16 + k * 4 + c) * T + t] * sd + mo; let bord = q == 0 || q == NF / 2; let (ar, ai, br, bi) = (z(0), if bord { 0.0 } else { z(1) }, z(2), if bord { 0.0 } else { z(3) }); re[q] += ar - bi; im[q] += ai + br; if !bord { re[NF - q] = ar + bi; im[NF - q] = br - ai; } } self.fft.run(&mut re, &mut im, true); for i in 0..NF { a[t * HOP + i] += re[i]; b[t * HOP + i] += im[i]; } }
            for i in 0..FEN { let j = i + NF / 2; let e = 64.0 / ((j / HOP).min(T - 1) + 1 - ((j + 1).saturating_sub(NF)).div_ceil(HOP)) as f32; o[2 * k * FEN + i] = a[j] * e; o[(2 * k + 1) * FEN + i] = b[j] * e; } } o }
    #[inline(always)] fn suite(&self, p: &mut Passe) { let m = &mut Mem::default(); let x = std::mem::replace(&mut p.x, Bloc::new(0, 0, 0)); let i = p.fait; p.fait += 1;
        p.x = if i < 3 { let f = x.f; let (y, s, l) = self.descend(&self.enc[i], &x, m); p.pile.push((s, l, f)); y } else if i < 9 { self.etage(i - 3, x, m) } else { let (s, l, f) = p.pile.pop().unwrap(); self.monte(&self.dec[i - 9], x, s, l, f, m) }; }
    #[inline(always)] fn etage(&self, i: usize, mut x: Bloc, m: &mut Mem) -> Bloc { let (f, c, t) = (x.f, x.c, x.t); let e = &self.et[i]; e.raies.run(&mut x.v, f, c, t, m); let mut y = tourne(&x.v, f, c, t); drop(x); e.temps.run(&mut y, t, c, f, m);
        // D'un étage à l'autre, le temps passe en fréquences (un motif qui revient devient un point), puis revient.
        if i % 2 == 0 { let n = c * f; let mut z = vec![0f32; T2 * 2 * n]; let mut o = vec![0f32; T2 * n]; for (q, a) in self.avant.iter().enumerate() { o.fill(0.0); a.mul(|k| &y[k * n..][..n], n, &mut o, &mut m.b); for k in 0..T2 { z[(k * 2 + q) * n..][..n].copy_from_slice(&o[k * n..][..n]); } } Bloc { f, c: 2 * c, t: T2, v: tourne(&z, T2, 2 * c, f) } }
        else { let h = c / 2; let n = h * f; let mut o = vec![0f32; T * n]; for (q, a) in self.retour.iter().enumerate() { a.mul(|k| &y[(k * 2 + q) * n..][..n], n, &mut o, &mut m.b); } Bloc { f, c: h, t: T, v: tourne(&o, T, h, f) } } }
    /// Commence une fenêtre stéréo de `FEN` échantillons.
    pub fn ouvre(&self, l: &[f32], r: &[f32]) -> Passe { #[cfg(target_arch = "x86_64")] if large() { #[target_feature(enable = "avx2,fma")] fn vite(s: &Scn, l: &[f32], r: &[f32]) -> Passe { s.spectre(l, r) } return unsafe { vite(self, l, r) }; } self.spectre(l, r) }
    /// Une étape de plus sur `ETAPES`. À la dernière, rend les 4 pistes stéréo à la suite (gauche, droite).
    pub fn avance(&self, p: &mut Passe) -> Option<Vec<f32>> { #[inline(always)] fn go(s: &Scn, p: &mut Passe) -> Option<Vec<f32>> { if p.fait < ETAPES { s.suite(p); } (p.fait == ETAPES).then(|| s.son(p)) } #[cfg(target_arch = "x86_64")] if large() { #[target_feature(enable = "avx2,fma")] fn vite(s: &Scn, p: &mut Passe) -> Option<Vec<f32>> { go(s, p) } return unsafe { vite(self, p) }; } go(self, p) }
    /// Une fenêtre d'un coup.
    pub fn run(&self, l: &[f32], r: &[f32]) -> Vec<f32> { let mut p = self.ouvre(l, r); loop { if let Some(y) = self.avance(&mut p) { return y; } } }
}

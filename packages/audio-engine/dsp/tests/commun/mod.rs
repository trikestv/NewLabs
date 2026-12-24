//! Voix d'essai : phrases, silences, consonnes, intonation et intensité variées. Aucun enregistrement, tout est calculé.
use newlabs_dsp::dsp::*;
pub const SR: f32 = 48000.0;
/// Une voyelle à `f` Hz (glissant vers `g`), dans trois formants.
pub fn voyelle(f: f32, g: f32, s: f32, amp: f32) -> Vec<f32> { let n = (s * SR) as usize; let mut ph = 0.0f32; let mut b = [Biquad::default(); 3]; for (q, (hz, w)) in b.iter_mut().zip([(620.0, 6.0), (1350.0, 9.0), (2700.0, 11.0)]) { q.set(Bq::Bp, hz, w, 0.0, SR); }
    (0..n).map(|i| { let u = i as f32 / n as f32; ph = (ph + lerp(f, g, u) / SR).fract(); let x = (ph * 2.0 - 1.0) * 0.4; let t = i as f32 / SR; let e = (t / 0.02).min((s - t) / 0.04).clamp(0.0, 1.0); (x * 0.25 + b[0].run(x, 0) * 1.2 + b[1].run(x, 0) * 0.8 + b[2].run(x, 0) * 0.5) * e * amp }).collect() }
/// Bruit de bouche entre `lo` et `hi` Hz, qui s'éteint en `dec` secondes.
pub fn bruit(lo: f32, hi: f32, s: f32, dec: f32, amp: f32) -> Vec<f32> { let mut r = Rng(77); let (mut a, mut b) = ([Biquad::default(); 2], [Biquad::default(); 2]); for q in &mut a { q.set(Bq::Hp, lo, 0.7, 0.0, SR); } for q in &mut b { q.set(Bq::Lp, hi, 0.7, 0.0, SR); } (0..(s * SR) as usize).map(|i| { let mut x = r.next(); for q in a.iter_mut().chain(b.iter_mut()) { x = q.run(x, 0); } x * (-(i as f32 / SR) / dec).exp() * amp }).collect() }
pub fn sil(s: f32) -> Vec<f32> { vec![0.0; (s * SR) as usize] }
/// Trois phrases séparées par des silences ; la deuxième est plus forte, la troisième reprend la première.
pub fn parle() -> Vec<f32> { let mut o = sil(0.2); for (amp, mel) in [(0.5, [150.0, 190.0, 165.0, 130.0]), (1.1, [180.0, 240.0, 270.0, 200.0]), (0.5, [150.0, 190.0, 165.0, 130.0])] { for (i, f) in mel.iter().enumerate() { o.extend(if i % 2 == 0 { bruit(4500.0, 14000.0, 0.03, 0.008, 0.5) } else { bruit(1400.0, 3200.0, 0.03, 0.009, 0.6) }); o.extend(voyelle(*f, f * 1.08, 0.2, amp)); o.extend(sil(0.03)); } o.extend(sil(1.1)); } o.extend(sil(2.6)); o.truncate(o.len() / BLOCK * BLOCK); o }

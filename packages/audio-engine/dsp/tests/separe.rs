//! Séparation avec le vrai petit modèle : chaque son doit ressortir sur la bonne piste, et rien ne doit être inventé.
use newlabs_dsp::{dsp::Rng, separe::{Scn, FEN, PISTES}};
fn net() -> Scn { Scn::new(&std::fs::read(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../apps/web/public/modeles/pistes-4.bin")).unwrap()).expect("modèle illisible") }
/// Énergie d'une piste, gauche et droite.
fn force(y: &[f32], p: usize) -> f32 { y[2 * p * FEN..2 * (p + 1) * FEN].iter().map(|v| v * v).sum::<f32>() }
#[test] fn batterie_et_basse_a_leur_place() {
    let (mut bat, mut bas) = (vec![0f32; FEN], vec![0f32; FEN]); let mut g = Rng(3);
    // 120 BPM : une grosse caisse et un charleston en bruit, et une basse tenue de quatre notes.
    for k in 0..21 { let a = k * 22050; for j in 0..11025 { if a + j < FEN { let t = j as f32 / 44100.0; let f = 50.0 + 120.0 * (-t * 40.0).exp(); bat[a + j] += (std::f32::consts::TAU * f * t).sin() * (-t * 14.0).exp() * 0.6; } } for j in 0..3000 { let i = a + 11025 + j; if i < FEN { bat[i] += g.next() * (-(j as f32) / 500.0).exp() * 0.25; } } }
    for (i, v) in bas.iter_mut().enumerate() { let t = i as f32 / 44100.0; let f = [55.0, 43.65, 65.41, 49.0][(t / 2.0) as usize % 4]; for h in 1..5 { *v += (std::f32::consts::TAU * f * h as f32 * t).sin() / (h * h) as f32 * 0.2; } }
    let x: Vec<f32> = bat.iter().zip(&bas).map(|(a, b)| a + b).collect(); let y = net().run(&x, &x); assert_eq!(y.len(), 8 * FEN); let e: Vec<f32> = (0..4).map(|p| force(&y, p)).collect(); let sdr = |p: usize, v: &[f32]| { let d: f32 = y[2 * p * FEN..][..FEN].iter().zip(v).map(|(a, b)| (a - b) * (a - b)).sum(); 10.0 * (v.iter().map(|v| v * v).sum::<f32>() / d).log10() };
    assert!(sdr(0, &bat) > 8.0, "batterie {} dB, {e:?} {PISTES:?}", sdr(0, &bat)); assert!(sdr(1, &bas) > 10.0, "basse {} dB, {e:?}", sdr(1, &bas)); assert!(e[3] < 0.01 * (e[0] + e[1]), "de la voix là où il n'y en a pas : {e:?}");
    // Les quatre pistes ensemble redonnent presque le morceau.
    let d: f32 = (0..FEN).map(|i| { let s: f32 = (0..4).map(|p| y[2 * p * FEN + i]).sum(); (s - x[i]) * (s - x[i]) }).sum(); let r = 10.0 * (x.iter().map(|v| v * v).sum::<f32>() / d).log10(); assert!(r > 14.0, "somme des pistes : {r} dB"); }
#[test] fn silence_et_fichier_abime() { let n = net(); let z = vec![0f32; FEN]; assert!(n.run(&z, &z).iter().all(|v| v.is_finite() && v.abs() < 1e-3)); assert!(Scn::new(b"SCN1").is_none()); assert!(Scn::new(&[0; 5000]).is_none()); }

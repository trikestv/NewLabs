//! Détection d'accords : suites connues, jouées avec un son riche en harmoniques et une batterie de bruit.
use newlabs_dsp::{chords::{Nets, Song}, dsp::Rng, inst::Sample};
const Q: [&str; 14] = ["min", "maj", "dim", "aug", "min6", "maj6", "min7", "minmaj7", "maj7", "7", "dim7", "hdim7", "sus2", "sus4"];
fn iv(q: &str) -> &'static [i32] { match q { "min" => &[0, 3, 7], "maj" => &[0, 4, 7], "dim" => &[0, 3, 6], "min7" => &[0, 3, 7, 10], "maj7" => &[0, 4, 7, 11], "7" => &[0, 4, 7, 10], "sus4" => &[0, 5, 7], _ => unreachable!() } }
/// `cents` : désaccord de l'instrument ; `sr` : fréquence du fichier.
fn joue(suite: &[(i32, &str)], bpm: f32, cents: f32, sr: f32, bruit: f32) -> Sample {
    let bar = 240.0 / bpm; let n = ((suite.len() as f32 * bar + 0.5) * sr) as usize; let mut y = vec![0.0f32; n]; let mut g = Rng(9);
    for (i, (r, q)) in suite.iter().enumerate() { let t0 = i as f32 * bar; let mut ns: Vec<i32> = iv(q).iter().map(|v| 48 + r + 12 * (*r < 5) as i32 + v).collect(); ns.push(36 + r);
        for m in ns { for k in 0..4 { let f0 = 440.0 * 2f32.powf((m as f32 - 69.0 + cents / 100.0) / 12.0); let a = ((t0 + k as f32 * bar / 4.0) * sr) as usize; for j in 0..(bar / 4.0 * sr) as usize { if a + j >= n { break; } let t = j as f32 / sr; let e = (t / 0.005).min(1.0) * (-t * 3.0).exp(); let mut v = 0.0; for h in 1..=6 { v += (std::f32::consts::TAU * f0 * h as f32 * t).sin() / (h * h) as f32; } y[a + j] += v * e * 0.12; } } }
        for k in 0..4 { let a = ((t0 + k as f32 * bar / 4.0) * sr) as usize; for j in 0..(0.05 * sr) as usize { if a + j < n { y[a + j] += g.next() * bruit * (-(j as f32) / (0.012 * sr)).exp(); } } } }
    Sample { sr, ch: vec![y] }
}
fn lit(s: &Sample, lv: u32) -> (f32, f32, Vec<(f32, f32, i32, usize)>) {
    let net = Nets::new(&std::fs::read(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../apps/web/public/modeles/accords-2.bin")).unwrap()).expect("modèle illisible"); let mut g = Song::new(s, net.seconds()); while g.step(&net) < 1.0 {} let j = g.read(lv, 1.0);
    let f = |o: &str, k: &str| -> f32 { let i = o.find(&format!("\"{k}\":")).unwrap() + k.len() + 3; o[i..].split([',', '}', ']']).next().unwrap().parse().unwrap() };
    let c = j[j.find("\"chords\":[").unwrap() + 10..].split("{").skip(1).map(|o| (f(o, "a"), f(o, "b"), f(o, "r") as i32, f(o, "q") as usize)).collect(); (g.bpm, g.tune, c)
}
fn juste(suite: &[(i32, &str)], bpm: f32, c: &[(f32, f32, i32, usize)]) -> f32 { let bar = 240.0 / bpm; let (mut ok, mut tot) = (0, 0); let mut t = 0.1; while t < suite.len() as f32 * bar - 0.05 { let w = suite[(t / bar) as usize]; if let Some(x) = c.iter().find(|x| x.0 <= t && t < x.1) { ok += (x.2 == w.0 && Q[x.3] == w.1) as i32; } tot += 1; t += 0.02; } ok as f32 / tot as f32 }
const POP: [(i32, &str); 8] = [(9, "min"), (5, "maj"), (0, "maj"), (7, "maj"), (9, "min"), (5, "maj"), (0, "maj"), (7, "maj")];
#[test] fn suite_simple() { let (bpm, _, c) = lit(&joue(&POP, 100.0, 0.0, 44100.0, 0.3), 1); assert!((bpm - 100.0).abs() < 0.7, "tempo {bpm}"); let k = juste(&POP, 100.0, &c); assert!(k > 0.95, "{k} {c:?}"); for x in &c[1..c.len().min(8)] { let e = (x.0 / 2.4 - (x.0 / 2.4).round()).abs() * 2.4; assert!(e < 0.06, "changement décalé de {e} s"); } }
/// Avec ce son simple, le modèle lit parfois « do majeur septième » comme « do majeur » : on exige toutes les fondamentales et 70 % de types exacts.
#[test] fn septiemes() { let s = [(2, "min7"), (7, "7"), (0, "maj7"), (9, "min7"), (2, "min7"), (7, "7"), (0, "maj7"), (9, "min7")]; let (_, _, c) = lit(&joue(&s, 90.0, 0.0, 44100.0, 0.2), 1); let k = juste(&s, 90.0, &c); assert!(k > 0.7, "{k} {c:?}"); assert!(s.iter().enumerate().all(|(i, x)| c.get(i).is_some_and(|y| y.2 == x.0)), "fondamentales {c:?}"); }
#[test] fn instrument_desaccorde() { let (_, t, c) = lit(&joue(&POP, 100.0, 35.0, 48000.0, 0.2), 0); assert!((t - 0.35).abs() < 0.1, "accord fin {t}"); let k = juste(&POP, 100.0, &c); assert!(k > 0.93, "{k}"); }
#[test] fn niveau_simple_ne_rend_que_majeur_et_mineur() { let s = [(2, "min7"), (7, "7"), (0, "maj7"), (5, "sus4")]; let (_, _, c) = lit(&joue(&s, 90.0, 0.0, 44100.0, 0.1), 0); assert!(c.iter().all(|x| x.2 < 0 || x.3 < 2), "{c:?}"); }
#[test] fn silence_et_son_court() { let son = |x: Vec<f32>| Sample { sr: 44100.0, ch: vec![x] }; let (_, _, c) = lit(&son(vec![0.0; 44100 * 4]), 1); assert!(c.iter().all(|x| x.2 < 0), "{c:?}"); let (_, _, c) = lit(&joue(&POP[..1], 100.0, 0.0, 44100.0, 0.0), 1); assert!(!c.is_empty()); let _ = lit(&son(vec![0.1; 900]), 1); }

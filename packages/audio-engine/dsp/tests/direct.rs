//! S'entendre en direct : la voix du micro traverse les effets de la piste sans attendre le reste du morceau.
use newlabs_dsp::{dsp::*, engine::*, fx::*, pitch::*}; const SR: f32 = 48000.0;
fn slot(id: &str, direct: bool, r: &[(usize, f32)]) -> Slot { let mut s = Slot::new(find(id).unwrap(), SR); if direct { s.direct(); } for (i, v) in r { s.set(*i, *v); } s.snap(); s }
/// Une voix d'essai : harmoniques décroissantes, léger vibrato.
fn voix(f: f32, n: usize) -> Vec<f32> { let mut p = 0.0f32; (0..n).map(|i| { p += f * (1.0 + 0.002 * sin1(5.0 * i as f32 / SR)) / SR; p -= p.floor(); (1..12).map(|h| sin1(p * h as f32) / h as f32).sum::<f32>() * 0.2 }).collect() }
fn passe(s: &mut Slot, x: &[f32]) -> Vec<f32> { let mut o = x.to_vec(); let mut r = o.clone(); for (a, b) in o.chunks_exact_mut(BLOCK).zip(r.chunks_exact_mut(BLOCK)) { s.run(a, b, &Ctx { sr: SR, bpm: 120.0, beat: 0.0, playing: false, sc: None }); } o }
fn hauteur(x: &[f32]) -> f32 { let mut d = Detector::new(SR); for v in x { d.push(*v); } d.f0 }
/// Retard entre deux sons, par le début d'une attaque.
fn attaque(y: &[f32], seuil: f32) -> usize { y.iter().position(|v| v.abs() > seuil).unwrap() }

#[test] fn autotune_en_direct_corrige_sans_retard() {
    for (f, juste) in [(226.0, 220.0), (452.0, 440.0), (113.0, 110.0), (84.5, 82.41), (135.0, 130.81), (300.0, 293.66)] { let x = voix(f, 96000 - 96000 % BLOCK); let mut s = slot("tune", true, &[(1, 1.0), (2, 0.0), (4, 1.0)]); assert_eq!(s.lat(), 0); let y = passe(&mut s, &x); let h = hauteur(&y[48000..90000]); let c = 1200.0 * (h / juste).log2(); println!("{f} Hz → {h:.1} ({c:+.0} cents)"); assert!(c.abs() < 15.0, "{f} → {h}");
        // Aucun clic : la pente ne dépasse jamais nettement celle de la voix d'origine. Et le volume tient.
        let pente = |z: &[f32]| z[24000..90000].windows(2).fold(0f32, |m, w| m.max((w[1] - w[0]).abs())); assert!(pente(&y) < pente(&x) * 1.35, "{f} : clic {} contre {}", pente(&y), pente(&x)); let rms = |z: &[f32]| (z[24000..90000].iter().map(|v| v * v).sum::<f32>() / 66000.0).sqrt(); let g = to_db(rms(&y) / rms(&x)); assert!(g.abs() < 1.0, "{f} : volume {g} dB"); }
    // Une attaque ressort en moins d'une période et demie, contre 32 ms pour la prise.
    let mut x = vec![0.0; 24064]; x.extend(voix(113.0, 24064)); let t = attaque(&x, 0.1); let r = attaque(&passe(&mut slot("tune", true, &[(1, 1.0), (2, 0.0)]), &x), 0.1) - t; let l = attaque(&passe(&mut slot("tune", false, &[(1, 1.0), (2, 0.0)]), &x), 0.1) - t; println!("direct {:.1} ms, prise {:.1} ms", r as f32 / 48.0, l as f32 / 48.0); assert!(r < 640 && l > 1300, "{r} {l}");
}
#[test] fn une_voix_transposee_garde_le_traitement_complet() { let mut s = slot("tune", true, &[]); assert_eq!(s.lat(), 0); s.set(7, 5.0); s.snap(); assert_eq!(s.lat(), 1536); }
#[test] fn harmoniseur_en_direct_laisse_passer_la_voix() { let mut x = vec![0.0; 24064]; x.extend(voix(200.0, 24064)); let t = attaque(&x, 0.1); let y = passe(&mut slot("harmony", true, &[]), &x); assert!(attaque(&y, 0.1) - t < 8); }

fn moteur() -> Engine { let mut e = Engine::new(SR); e.add_track(1, false); e.track(1).unwrap().slots.push(Slot::new(find("pitch").unwrap(), SR)); e.tracks[0].slots.push(Slot::new(find("lim_clean").unwrap(), SR)); e.add_track(9, false); let t = e.track(9).unwrap(); t.direct = true; t.monitor = true; e.snap(); e }
fn micro(e: &mut Engine, x: &[f32]) -> Vec<f32> { let mut o = vec![]; for b in x.chunks_exact(BLOCK) { e.input[0].copy_from_slice(b); e.input[1].copy_from_slice(b); e.process(); o.extend_from_slice(&e.out[0]); } o }
#[test] fn la_voix_directe_sort_dans_le_meme_bloc() { let mut e = moteur(); let avant = e.latency(); let mut x = vec![0.0; 9600]; x[4900] = 0.5; let y = micro(&mut e, &x[..9600 - 9600 % BLOCK]); assert_eq!(attaque(&y, 0.1), 4900, "aucun échantillon de retard, malgré 43 ms d'effets ailleurs"); assert!((y[4900] - 0.5).abs() < 0.02, "{}", y[4900]); let mut s = Engine::new(SR); s.add_track(1, false); s.track(1).unwrap().slots.push(Slot::new(find("pitch").unwrap(), SR)); s.tracks[0].slots.push(Slot::new(find("lim_clean").unwrap(), SR)); assert_eq!(avant, s.latency(), "la copie ne décale pas les prises"); }
#[test] fn coupee_seule_ou_trop_forte() { let x: Vec<f32> = (0..12800).map(|i| 0.9 * sin1(440.0 * i as f32 / SR)).collect(); let pk = |y: &[f32]| y[6400..].iter().fold(0f32, |m, v| m.max(v.abs()));
    let mut e = moteur(); e.track(1).unwrap().solo = true; assert!(pk(&micro(&mut e, &x)) > 0.8, "un solo ailleurs ne la coupe pas"); let mut e = moteur(); e.track(9).unwrap().mute = true; assert!(pk(&micro(&mut e, &x)) < 1e-4); let mut e = moteur(); e.track(9).unwrap().gain = 4.0; let p = pk(&micro(&mut e, &x)); assert!(p <= 1.0 && p > 0.95, "{p}"); let mut e = moteur(); e.tracks[0].gain = 0.5; let p = pk(&micro(&mut e, &x)); assert!((p - 0.45).abs() < 0.02, "volume général : {p}"); }

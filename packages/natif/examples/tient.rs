//! Tient un plugin ouvert comme le ferait un logiciel de musique : chargé, sa fenêtre à l'écran, du son qui passe. `tient NewLabs.vst3` ; une ligne sur l'entrée standard termine, et l'état du plugin est écrit. Sert à l'essai Windows (tools/essai-plugin.mjs).
use newlabs_dsp::inst::Sample; use newlabs_natif::{coeur::Ordre, moteur::{greffe, rend}, vst::{self, Registre}}; use std::sync::{atomic::{AtomicBool, AtomicU32, Ordering::Relaxed}, Arc};
fn a(n: &str, v: &[f64]) -> Ordre { Ordre::Appel(n.into(), v.to_vec()) }
fn joue(r: &Registre, n: u32) -> f32 { let x: Vec<f32> = (0..24000).map(|i| (i as f32 * 0.05).sin() * 0.4 * (-((i % 12000) as f32) / 4000.0).exp()).collect(); let v = vec![a("set_bpm", &[120.0]), a("track_add", &[1.0, 0.0]), a("track_mix", &[1.0, 1.0, 0.0, 0.0, 0.0, 0.0, 0.0]), Ordre::Son(1, Sample { ch: vec![x], sr: 48000.0 }), a("clip_add", &[1.0, 1.0, 0.0, 0.0, 1.0, 1.0, 0.0, 0.0, 1.0, 0.0, 1.0, 1.0]), Ordre::Vst(n, 1, Some(0))]; rend(greffe(v, r), 48000.0, 0.0, 24000, &AtomicU32::new(0), &AtomicBool::new(false)).unwrap().l.iter().fold(0f32, |m, x| m.max(x.abs())) }
fn main() {
    let c = std::env::args().nth(1).expect("chemin du plugin"); let f = vst::fiches(&c).expect("lecture").remove(0); let mut r = Registre::default(); let n = r.charge(&f, 48000.0, false, None).expect("chargement"); println!("chargé {} {}", f.nom, f.version);
    let fini = Arc::new(AtomicBool::new(false)); { let f = fini.clone(); std::thread::spawn(move || { let mut l = String::new(); let _ = std::io::stdin().read_line(&mut l); f.store(true, Relaxed); }); }
    #[cfg(windows)] match newlabs_natif::fenetre::ouvre(n, r.vois(n).unwrap(), 0, "NewLabs essai") { Ok(()) => println!("fenêtre {:?}", newlabs_natif::fenetre::mesure(n)), Err(e) => println!("ÉCHEC fenêtre : {e}") }
    let mut crete = 0f32; let t = std::time::Instant::now(); let mut dernier = 0; while !fini.load(Relaxed) && t.elapsed().as_secs() < 180 {
        #[cfg(windows)] unsafe { use windows::Win32::UI::WindowsAndMessaging::*; let mut m = MSG::default(); while PeekMessageW(&mut m, None, 0, 0, PM_REMOVE).as_bool() { let _ = TranslateMessage(&m); DispatchMessageW(&m); } }
        if t.elapsed().as_millis() / 100 != dernier { dernier = t.elapsed().as_millis() / 100; crete = joue(&r, n); } std::thread::sleep(std::time::Duration::from_millis(5)); }
    let e = r.vois(n).unwrap().etat(); let x = String::from_utf8_lossy(&e).into_owned(); let i = x.find("{\"fx\"").unwrap_or(0); let mut d = serde_json::Deserializer::from_str(&x[i..]).into_iter::<serde_json::Value>(); println!("crête {crete:.3}"); println!("ETAT {}", d.next().and_then(|v| v.ok()).unwrap_or_default());
    #[cfg(windows)] newlabs_natif::fenetre::ferme(n); r.libere(n); println!("fermé");
}

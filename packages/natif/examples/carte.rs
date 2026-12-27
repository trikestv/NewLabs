//! Essai sur une vraie carte son Windows (ou un câble virtuel qui renvoie la sortie vers le micro) : `cargo run --release --example carte`
use newlabs_natif::{coeur::{Ordre, Retour}, moteur::{Choix, Moteur}}; use std::time::{Duration, Instant};
fn a(n: &str, v: &[f64]) -> Ordre { Ordre::Appel(n.into(), v.to_vec()) }
fn attend(m: &Moteur, s: f32, mut f: impl FnMut(&Retour) -> bool) -> bool { let t = Instant::now(); while t.elapsed().as_secs_f32() < s { for r in m.retours() { if let Retour::Perdu(e) | Retour::MicroPerdu(e) = &r { println!("  PERDU {e}"); } if f(&r) { return true; } } std::thread::sleep(Duration::from_millis(5)); } false }
fn main() {
    #[cfg(windows)] match newlabs_natif::son::appareils() { Ok((s, e)) => { for (t, l) in [("sortie", s), ("micro", e)] { for (id, nom, def) in l { println!("{t} : {nom}{} {id}", if def { " (par défaut)" } else { "" }); } } } Err(e) => println!("liste impossible : {e}") }
    let mut echecs = 0; for (exclusif, trames) in [(false, 128), (false, 480), (true, 128), (true, 480)] {
        println!("── {} {trames}", if exclusif { "exclusif" } else { "partagé" }); let t0 = Instant::now(); let m = match Moteur::ouvre(Choix { sortie: String::new(), exclusif, trames, sr: 0 }) { Ok(m) => m, Err(e) => { println!("  refusé : {e}"); if !exclusif { echecs += 1; } continue; } };
        println!("  ouvert en {} ms : {:?}", t0.elapsed().as_millis(), m.infos); let mic = m.micro(Some("")); println!("  micro : {mic:?}"); let (mut n, mut ch, mut b0, mut b1, mut att) = (0, 0f32, -1.0, 0.0, 0.0); m.ordres(vec![a("set_bpm", &[120.0]), a("play", &[0.0])]); let t = Instant::now(); attend(&m, 3.0, |r| { if let Retour::Mesure { b, load, mic, .. } = r { n += 1; ch = ch.max(*load); att = *mic; if b0 < 0.0 { b0 = *b; } b1 = *b; } false });
        let vit = (b1 - b0) / 2.0 / t.elapsed().as_secs_f64(); println!("  {n} mesures en 3 s, vitesse {vit:.3}, charge {:.1} %", ch * 100.0); if !(0.93..1.05).contains(&vit) { println!("  ÉCHEC la lecture n'avance pas à la bonne vitesse"); echecs += 1; }
        if mic.is_ok() { m.ordres(vec![a("stop", &[]), a("calib_start", &[])]); std::thread::sleep(Duration::from_millis(3700)); m.ordres(vec![Ordre::Demande(1.0, "calib_result".into(), vec![])]); let mut v = -2.0; attend(&m, 2.0, |r| if let Retour::Reponse(_, x) = r { v = *x; true } else { false }); let sr = m.infos.sr; println!("  aller-retour mesuré : {}", if v < 0.0 { "clics non captés".into() } else { format!("{:.1} ms (annoncé {:.1})", v / sr * 1000.0, m.infos.sortie_ms + mic.as_ref().map_or(0.0, |i| i.ms) + att * 1000.0) }); }
        let t = Instant::now(); drop(m); println!("  fermé en {} ms", t.elapsed().as_millis());
    } if echecs > 0 { println!("{echecs} échec(s)"); std::process::exit(1); } println!("carte son : tout passe");
}

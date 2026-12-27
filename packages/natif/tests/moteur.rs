// Le moteur natif contre la carte son d'essai : lecture, mesures, prise, calibrage, paquets abîmés.
use newlabs_natif::{coeur::{Coeur, Ordre, Retour}, moteur::{Choix, Moteur}, proto}; use std::time::{Duration, Instant};
fn paquet(json: &str, brut: &[u8]) -> Vec<u8> { let mut o = (json.len() as u32).to_le_bytes().to_vec(); o.extend_from_slice(json.as_bytes()); while o.len() % 8 != 0 { o.push(0); } o.extend_from_slice(brut); o }
fn sinus(n: usize, f: f32) -> Vec<u8> { (0..n).flat_map(|i| ((std::f32::consts::TAU * f * i as f32 / 48000.0).sin() * 0.5).to_le_bytes()).collect() }
fn attend(m: &Moteur, s: f32, mut f: impl FnMut(Retour) -> bool) { let t = Instant::now(); while t.elapsed().as_secs_f32() < s { for r in m.retours() { if f(r) { return; } } std::thread::sleep(Duration::from_millis(10)); } panic!("rien en {s} s"); }
#[test] fn joue_un_clip_et_enregistre_ce_que_le_micro_entend() {
    let m = Moteur::ouvre(Choix { sortie: "essai".into(), trames: 128, ..Default::default() }).unwrap(); m.micro(Some("")).unwrap(); let n = 48000;
    let j = format!(r#"[["set_bpm",120],["@smp",1,48000,[{{"f":[0,{n}]}}]],["track_add",1,0],["clip_add",1,1,0,0,1,1,0,0,1,0,1,1],["track_mix",1,1,0,0,0,0,0],["@rec",1,1],["play",0]]"#); m.ordres(proto::lit(&paquet(&j, &sinus(n, 440.0))).unwrap());
    let (mut pris, mut fort) = (vec![], 0f32); attend(&m, 4.0, |r| { match r { Retour::Prise { l, r, b, .. } => { assert!(b >= 0.0); assert_eq!(r.unwrap().len(), l.len()); pris.extend(l); } Retour::Mesure { m, .. } => fort = fort.max(m[4]), _ => {} } pris.len() > 40000 && fort > 0.3 });
    m.ordres(proto::lit(&paquet(r#"[["@stoprec"],["stop"],["@ask",7,["latency"]]]"#, &[])).unwrap()); let mut fin = false; attend(&m, 2.0, |r| { match r { Retour::FinPrise => fin = true, Retour::Reponse(id, v) => { assert_eq!((id, v), (7.0, 0.0)); return fin; } _ => {} } false });
    let p = pris.iter().fold(0f32, |m, x| m.max(x.abs())); assert!((0.4..0.6).contains(&p), "{p}");
}
#[test] fn mesure_le_retard_du_micro() {
    let m = Moteur::ouvre(Choix { sortie: "essai".into(), trames: 128, ..Default::default() }).unwrap(); m.micro(Some("")).unwrap(); std::thread::sleep(Duration::from_millis(400)); m.ordres(proto::lit(&paquet(r#"[["calib_start"]]"#, &[])).unwrap()); std::thread::sleep(Duration::from_millis(3600));
    m.ordres(proto::lit(&paquet(r#"[["@ask",1,["calib_result"]]]"#, &[])).unwrap()); attend(&m, 2.0, |r| if let Retour::Reponse(_, v) = r { assert!((480.0..2400.0).contains(&v), "retard {v}"); true } else { false });
}
#[test] fn paquets_abimes_refuses() {
    for (j, b) in [(r#"[["@smp",1,48000,[{"f":[0,99]}]]]"#, 8), (r#"[["@smp",1,48000,[]]]"#, 0), (r#"[["@buf",[1,2],"notes_set",1,5]]"#, 0), (r#"[["@buf",[1,2],"init",1]]"#, 0), (r#"[["@truc"]]"#, 0), (r#"{"a":1}"#, 0), (r#"[["@smp",-4,48000,[{"f":[0,1]}]]]"#, 8), (r#"[["@smp",1,48000,[{"f":[18446744073709551615,9]}]]]"#, 8)] { assert!(proto::lit(&paquet(j, &vec![0; b])).is_err(), "{j}"); }
    assert!(proto::lit(&[9, 0, 0]).is_err()); assert!(proto::lit(&[200, 0, 0, 0, 91]).is_err()); assert!(proto::lit(&[]).unwrap().is_empty()); let o = proto::lit(&paquet(r#"[["inconnu",1],["fx_insert",0,0,-1]]"#, &[])).unwrap(); let mut c = Coeur::new(48000.0); for x in o { c.ordre(x, &mut |_| {}); }
}
#[test] fn deux_moteurs_ne_se_melangent_pas() {
    let un = |bpm: f64| std::thread::spawn(move || { let mut c = Coeur::new(48000.0); c.ordre(Ordre::Appel("set_bpm".into(), vec![bpm]), &mut |_| {}); c.ordre(Ordre::Appel("play".into(), vec![0.0]), &mut |_| {}); let (mut l, mut r) = ([0f32; 128], [0f32; 128]); for _ in 0..3750 { c.bloc(None, &mut l, &mut r, &mut |_| {}); } c.moteur().beat() }); let (a, b) = (un(60.0), un(180.0)); let (a, b) = (a.join().unwrap(), b.join().unwrap()); assert!((a - 10.0).abs() < 0.01, "{a}"); assert!((b - 30.0).abs() < 0.01, "{b}");
}
#[test] fn banque_en_plusieurs_bouts() {
    let m = Moteur::ouvre(Choix { sortie: "essai".into(), trames: 256, ..Default::default() }).unwrap(); let d: Vec<u8> = (0..48000).flat_map(|i| (((i as f32 * 0.0576).sin() * 16000.0) as i16).to_le_bytes()).collect(); let (a, b) = d.split_at(60000);
    m.ordres(proto::lit(&paquet(r#"[["track_add",1,0],["track_mix",1,1,0,0,0,0,0],["inst_set",1,1,0],["@bank",1,1,48000,48000],["@bankd",1,30000,{"i":[0,18000]}]]"#, b)).unwrap()); m.ordres(proto::lit(&paquet(r#"[["@bankd",1,0,{"i":[0,30000]}],["@buf",[0,1,60,0,127,0,1,0,0,0,0,1],"zones_set",1,1,1],["note_on",1,60,1]]"#, a)).unwrap());
    let mut fort = 0f32; attend(&m, 3.0, |r| { if let Retour::Mesure { m, .. } = r { fort = fort.max(m[4]); } fort > 0.05 });
    for j in [r#"[["@bank",1,1,48000,0]]"#, r#"[["@bank",1,1,48000,900000000]]"#, r#"[["@bankd",1,0]]"#] { assert!(proto::lit(&paquet(j, &[])).is_err(), "{j}"); }
}

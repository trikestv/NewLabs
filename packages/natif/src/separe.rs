//! Séparation sans navigateur : chaque cœur prend une fenêtre de 11 s, et les pistes sortent dans l'ordre du morceau.
use newlabs_dsp::separe::{Scn, ETAPES, FEN}; use std::{collections::HashMap, panic::{catch_unwind, AssertUnwindSafe}, sync::{atomic::{AtomicBool, AtomicUsize, Ordering::*}, Arc, Mutex}, thread};
/// Ce que deux fenêtres voisines ont en commun (1,1 s), comme dans `pistes.ts`.
const COMMUN: usize = 48640; const PAS: usize = FEN - COMMUN;
fn fenetres(n: usize) -> usize { if n <= FEN { 1 } else { (n - FEN).div_ceil(PAS) + 1 } }
#[derive(Default)] struct Sortie { y: Vec<Vec<i16>>, attente: HashMap<usize, Vec<i16>>, bout: Vec<Vec<i16>>, posees: usize, pret: usize, err: String }
/// Une séparation en cours. Quand on l'oublie, le calcul s'arrête à l'étape suivante.
pub struct Travail { n: usize, fen: usize, pas: Arc<AtomicUsize>, stop: Arc<AtomicBool>, s: Arc<Mutex<Sortie>>, pub fils: usize }
impl Drop for Travail { fn drop(&mut self) { self.stop.store(true, Relaxed); } }
/// Mémoire libre, en Mo. Inconnue : on fait comme s'il y avait 2 Go.
fn libre() -> usize {
    #[cfg(windows)] { use windows::Win32::System::SystemInformation::{GlobalMemoryStatusEx, MEMORYSTATUSEX}; let mut m = MEMORYSTATUSEX { dwLength: size_of::<MEMORYSTATUSEX>() as u32, ..Default::default() }; if unsafe { GlobalMemoryStatusEx(&mut m) }.is_ok() { return (m.ullAvailPhys >> 20) as usize; } }
    #[cfg(not(windows))] if let Some(k) = std::fs::read_to_string("/proc/meminfo").ok().and_then(|t| t.lines().find(|l| l.starts_with("MemAvailable"))?.split_whitespace().nth(1)?.parse::<usize>().ok()) { return k >> 10; }
    2048 }
/// Un cœur reste libre pour l'interface, et le calcul ne prend jamais plus de la moitié de la mémoire disponible.
fn combien(fen: usize, mo: usize) -> usize { let c = thread::available_parallelism().map_or(2, |c| c.get()); (c.saturating_sub(1)).min(fen).min(libre() / 2 / mo).max(1) }
impl Travail {
    /// `son` : gauche et droite, 44 100 Hz. `mo` : mémoire que demande une fenêtre.
    pub fn lance(net: Arc<Scn>, son: [Vec<f32>; 2], mo: usize) -> Travail {
        let n = son[0].len().min(son[1].len()); let fen = fenetres(n); let fils = combien(fen, mo); let t = Travail { n, fen, pas: Default::default(), stop: Default::default(), s: Arc::new(Mutex::new(Sortie { y: vec![vec![0; n]; 8], bout: vec![vec![]; 8], ..Default::default() })), fils }; let son = Arc::new(son); let suivante = Arc::new(AtomicUsize::new(0));
        for _ in 0..fils { let (net, son, suivante, pas, stop, s) = (net.clone(), son.clone(), suivante.clone(), t.pas.clone(), t.stop.clone(), t.s.clone()); let r = thread::Builder::new().name("separation".into()).spawn(move || { discret(); let go = || while !stop.load(Relaxed) { let i = suivante.fetch_add(1, SeqCst); if i >= fen { break; } let coupe = |c: usize| { let mut v = vec![0f32; FEN]; let a = i * PAS; let z = n.min(a + FEN); v[..z - a].copy_from_slice(&son[c][a..z]); v }; let mut p = net.ouvre(&coupe(0), &coupe(1));
                let y = loop { if stop.load(Relaxed) { return; } let y = net.avance(&mut p); pas.fetch_add(1, Relaxed); if let Some(y) = y { break y; } }; let y: Vec<i16> = y.iter().map(|v| (v * 16384.0).round() as i16).collect(); let mut s = s.lock().unwrap(); s.attente.insert(i, y); while let Some(y) = { let k = s.posees; s.attente.remove(&k) } { s.pose(n, &y); } };
                if catch_unwind(AssertUnwindSafe(go)).is_err() { stop.store(true, Relaxed); if let Ok(mut s) = s.lock() { s.err = "mémoire ou calcul".into(); } } }); if r.is_err() { t.s.lock().unwrap().err = "mémoire : aucun fil disponible".into(); } } t }
    pub fn n(&self) -> usize { self.n }
    /// Avancement de 0 à 1, échantillons définitifs, et l'erreur s'il y en a une.
    pub fn avance(&self) -> (f32, usize, String) { let s = match self.s.lock() { Ok(s) => s, Err(e) => e.into_inner() }; (self.pas.load(Relaxed) as f32 / (self.fen * ETAPES) as f32, s.pret, s.err.clone()) }
    /// Les 4 pistes stéréo de `a` à `z`, l'une après l'autre : batterie, basse, reste, voix.
    pub fn lis(&self, a: usize, z: usize) -> Vec<u8> { let s = match self.s.lock() { Ok(s) => s, Err(e) => e.into_inner() }; let z = z.min(s.pret); let a = a.min(z); s.y.iter().flat_map(|v| v[a..z].iter().flat_map(|v| v.to_le_bytes())).collect() }
}
impl Sortie { /// Pose la fenêtre suivante, fondue avec la précédente sur leur partie commune.
    fn pose(&mut self, n: usize, y: &[i16]) { let a = self.posees * PAS; let z = n.min(a + FEN); let der = z == n; for c in 0..8 { let s = &y[c * FEN..][..FEN]; let o = &mut self.y[c]; let d = if self.posees > 0 { for (j, (v, x)) in self.bout[c].iter().zip(s).enumerate().take(z - a) { let g = (j as f32 + 0.5) / COMMUN as f32; o[a + j] = (*v as f32 * (1.0 - g) + *x as f32 * g).round() as i16; } COMMUN } else { 0 }; let f = if der { z - a } else { PAS }; if f > d { o[a + d..a + f].copy_from_slice(&s[d..f]); } self.bout[c] = if der { vec![] } else { s[PAS..].to_vec() }; } self.posees += 1; self.pret = if der { n } else { a + PAS }; } }
/// Le reste de l'ordinateur passe avant : la musique en cours de lecture ne doit pas craquer.
fn discret() { #[cfg(windows)] unsafe { use windows::Win32::System::Threading::{GetCurrentThread, SetThreadPriority, THREAD_PRIORITY_BELOW_NORMAL}; let _ = SetThreadPriority(GetCurrentThread(), THREAD_PRIORITY_BELOW_NORMAL); } }
#[cfg(test)] mod tests { use super::*;
    /// Des fenêtres posées bout à bout redonnent le morceau, sans trou ni marche au raccord.
    #[test] fn raccords() { for n in [1000, FEN, FEN + 1, 2 * FEN + 777, FEN + 3 * PAS] { let f = |i: usize| ((i % 30011) as i32 - 15000) as i16; let mut s = Sortie { y: vec![vec![0; n]; 8], bout: vec![vec![]; 8], ..Default::default() }; for i in 0..fenetres(n) { let y: Vec<i16> = (0..8).flat_map(|_| (0..FEN).map(move |j| if i * PAS + j < n { f(i * PAS + j) } else { 0 })).collect(); s.pose(n, &y); } assert_eq!(s.pret, n); assert!((0..n).all(|i| s.y[5][i] == f(i)), "{n}"); } }
    #[test] fn petit_modele() { let d = std::fs::read(concat!(env!("CARGO_MANIFEST_DIR"), "/../../apps/web/public/modeles/pistes-4.bin")).unwrap(); let net = Arc::new(Scn::new(&d).unwrap()); let n = FEN + 60000; let x: Vec<f32> = (0..n).map(|i| (i as f32 * 0.0125).sin() * 0.3).collect(); let t = Travail::lance(net.clone(), [x.clone(), x.clone()], 300); while t.avance().1 < n { assert_eq!(t.avance().2, ""); thread::sleep(std::time::Duration::from_millis(50)); } let y = t.lis(0, n); assert_eq!(y.len(), n * 16); assert!(t.avance().0 > 0.999); let t = Travail::lance(net, [x.clone(), x], 300); let s = t.s.clone(); drop(t); thread::sleep(std::time::Duration::from_millis(4000)); assert!(Arc::strong_count(&s) == 1, "le calcul continue après l'arrêt"); }
}

//! Fils audio : un pour la sortie, qui porte le moteur, un pour le micro. La page envoie des ordres et relève les réponses.
use crate::{coeur::{Coeur, Ordre, Retour}, flux::{Anneau, Suivi}}; use newlabs_dsp::dsp::BLOCK;
use std::{sync::{atomic::{AtomicBool, Ordering::Relaxed}, mpsc::{channel, sync_channel, Receiver, Sender, SyncSender}, Arc, Mutex}, thread::JoinHandle, time::{Duration, Instant}};

#[derive(Clone, Debug, Default)] pub struct Choix { pub sortie: String, pub entree: Option<String>, pub exclusif: bool, pub trames: u32, pub sr: u32 }
#[derive(Clone, Debug, Default)] pub struct Infos { pub sr: f64, pub trames: u32, pub sortie_ms: f64, pub entree_ms: f64, pub exclusif: bool, pub nom_sortie: String, pub nom_entree: String, pub format: String }
pub struct Moteur { tx: Sender<Ordre>, rx: Mutex<Receiver<Retour>>, stop: Arc<AtomicBool>, fil: Option<JoinHandle<()>>, pub infos: Infos }
pub type Pret = SyncSender<Result<Infos, String>>;
/// Ce dont un pilote a besoin pour faire tourner le moteur.
pub struct Prise { pub rx: Receiver<Ordre>, pub tx: Sender<Retour>, pub stop: Arc<AtomicBool>, pub pret: Pret }
impl Moteur {
    pub fn ouvre(c: Choix) -> Result<Self, String> {
        let (tx, rx) = channel(); let (tr, rr) = channel(); let (pret, vu) = sync_channel(1); let stop = Arc::new(AtomicBool::new(false)); let p = Prise { rx, tx: tr, stop: stop.clone(), pret };
        let fil = std::thread::Builder::new().name("newlabs-son".into()).stack_size(8 << 20).spawn(move || { if c.sortie == "essai" { essai(c, p); return; } #[cfg(windows)] crate::son::joue(c, p); #[cfg(not(windows))] { let _ = p.pret.send(Err("Pas de carte son ici.".into())); } }).map_err(|e| e.to_string())?;
        match vu.recv_timeout(Duration::from_secs(12)) { Ok(Ok(infos)) => Ok(Self { tx, rx: Mutex::new(rr), stop, fil: Some(fil), infos }), Ok(Err(e)) => { let _ = fil.join(); Err(e) } Err(_) => { stop.store(true, Relaxed); Err("La carte son ne répond pas.".into()) } }
    }
    pub fn ordres(&self, v: Vec<Ordre>) { for o in v { let _ = self.tx.send(o); } }
    pub fn retours(&self) -> Vec<Retour> { self.rx.lock().map(|r| r.try_iter().take(4096).collect()).unwrap_or_default() }
}
impl Drop for Moteur { fn drop(&mut self) { self.stop.store(true, Relaxed); if let Some(f) = self.fil.take() { let _ = f.join(); } } }

/// Moteur et file de sortie : le pilote demande le nombre d'échantillons qu'il veut, le moteur avance par blocs de 128.
pub struct Table { pub c: Coeur, l: Vec<f32>, r: Vec<f32>, lu: usize, suivi: Option<(Arc<Anneau>, Suivi, usize)>, t: f64, n: usize }
impl Table {
    pub fn new(sr: f32) -> Self { Self { c: Coeur::new(sr), l: Vec::with_capacity(1 << 14), r: Vec::with_capacity(1 << 14), lu: 0, suivi: None, t: 0.0, n: 0 } }
    pub fn micro(&mut self, a: Arc<Anneau>, sr: f64, paquet: usize) { self.suivi = Some((a, Suivi::new(sr, self.c.sr as f64, paquet), paquet)); }
    pub fn retard_micro(&self) -> f64 { self.suivi.as_ref().map_or(0.0, |(a, s, _)| s.retard(a)) }
    pub fn ordres(&mut self, p: &Prise) { let tx = &p.tx; for o in p.rx.try_iter() { self.c.ordre(o, &mut |r| { let _ = tx.send(r); }); } }
    /// Donne `n` échantillons à `pose(i, gauche, droite)`.
    pub fn sort(&mut self, n: usize, p: &Prise, mut pose: impl FnMut(usize, f32, f32)) {
        let t0 = Instant::now(); let tx = &p.tx; while self.l.len() - self.lu < n { let mut e = ([0f32; BLOCK], [0f32; BLOCK]); let micro = if let Some((a, s, q)) = &mut self.suivi { s.prend(a, &mut e.0, &mut e.1, *q); true } else { false }; let mut o = ([0f32; BLOCK], [0f32; BLOCK]); self.c.bloc(micro.then_some((&e.0[..], &e.1[..])), &mut o.0, &mut o.1, &mut |r| { let _ = tx.send(r); }); if self.lu > 8192 { self.l.drain(..self.lu); self.r.drain(..self.lu); self.lu = 0; } self.l.extend_from_slice(&o.0); self.r.extend_from_slice(&o.1); }
        for i in 0..n { pose(i, self.l[self.lu + i], self.r[self.lu + i]); } self.lu += n; if self.lu == self.l.len() { self.l.clear(); self.r.clear(); self.lu = 0; }
        self.t += t0.elapsed().as_secs_f64(); self.n += n; let s = self.n as f64 / self.c.sr as f64; if s >= 1.0 { self.c.charge((self.t / s) as f32); self.t = 0.0; self.n = 0; }
    }
}
/// Carte son imaginaire pour les essais automatiques : 48 kHz, et le micro entend la sortie 480 échantillons plus tard.
fn essai(c: Choix, p: Prise) {
    let n = c.trames.clamp(64, 4096) as usize; let mut t = Table::new(48000.0); let a = Arc::new(Anneau::default()); if c.entree.is_some() { t.micro(a.clone(), 48000.0, n); } let mut ligne = std::collections::VecDeque::from(vec![[0f32; 2]; 480]);
    let _ = p.pret.send(Ok(Infos { sr: 48000.0, trames: n as u32, sortie_ms: n as f64 / 48.0, entree_ms: 10.0, exclusif: c.exclusif, nom_sortie: "Essai".into(), nom_entree: if c.entree.is_some() { "Essai".into() } else { String::new() }, format: "essai".into() })); let t0 = Instant::now(); let mut k = 0u64;
    while !p.stop.load(Relaxed) { t.ordres(&p); t.sort(n, &p, |_, l, r| ligne.push_back([l, r])); let m = ligne.len() - 480; if c.entree.is_some() { a.pousse(ligne.drain(..m)); } else { ligne.drain(..m); } k += n as u64; let d = Duration::from_secs_f64(k as f64 / 48000.0); if let Some(x) = d.checked_sub(t0.elapsed()) { std::thread::sleep(x); } }
}

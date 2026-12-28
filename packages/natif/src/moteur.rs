//! Fils audio : un pour la sortie, qui porte le moteur, un pour le micro. La page envoie des ordres et relève les réponses.
use crate::{coeur::{Coeur, Ordre, Retour}, flux::{Anneau, Suivi}, vst::Registre}; use newlabs_dsp::{dsp::BLOCK, inst::Bank}; use std::collections::HashMap;
use std::{sync::{atomic::{AtomicBool, AtomicU32, Ordering::Relaxed}, mpsc::{channel, sync_channel, Receiver, Sender, SyncSender}, Arc, Mutex}, thread::JoinHandle, time::{Duration, Instant}};

#[derive(Clone, Debug, Default)] pub struct Choix { pub sortie: String, pub exclusif: bool, pub trames: u32, pub sr: u32 }
#[derive(Clone, Debug, Default)] pub struct Infos { pub sr: f64, pub trames: u32, pub sortie_ms: f64, pub exclusif: bool, pub nom: String, pub format: String }
/// Micro ouvert : retard de la carte en millisecondes, et son nom. L'attente avant le moteur s'y ajoute : elle est dans chaque `Mesure`.
#[derive(Clone, Debug, Default)] pub struct InfosMicro { pub ms: f64, pub nom: String }
struct Micro { stop: Arc<AtomicBool>, fil: Option<JoinHandle<()>> } impl Drop for Micro { fn drop(&mut self) { self.stop.store(true, Relaxed); if let Some(f) = self.fil.take() { let _ = f.join(); } } }
pub struct Moteur { tx: Sender<Ordre>, tr: Sender<Retour>, rx: Mutex<Receiver<Retour>>, stop: Arc<AtomicBool>, fil: Option<JoinHandle<()>>, micro: Mutex<Option<Micro>>, boucle: Arc<Anneau>, choix: Choix, /** Un micro « par défaut » est ouvert : s'il change dans Windows, la page le sait. */ suit: Arc<AtomicBool>, remet: Arc<AtomicBool>, guet: Option<JoinHandle<()>>, banques: Mutex<HashMap<usize, (Bank, usize)>>, pub infos: Infos }
pub type Pret = SyncSender<Result<Infos, String>>;
/// Ce dont un pilote a besoin pour faire tourner le moteur.
pub struct Prise { pub rx: Receiver<Ordre>, pub tx: Sender<Retour>, pub stop: Arc<AtomicBool>, pub pret: Pret }
impl Moteur {
    pub fn ouvre(c: Choix) -> Result<Self, String> {
        let (tx, rx) = channel(); let (tr, rr) = channel(); let (pret, vu) = sync_channel(1); let stop = Arc::new(AtomicBool::new(false)); let boucle = Arc::new(Anneau::default()); let p = Prise { rx, tx: tr.clone(), stop: stop.clone(), pret }; let (choix, b) = (c.clone(), boucle.clone()); let (suit, remet) = (Arc::new(AtomicBool::new(false)), Arc::new(AtomicBool::new(false)));
        #[cfg(windows)] let avant = if c.sortie == "essai" { Default::default() } else { crate::son::defauts() };
        let fil = std::thread::Builder::new().name("newlabs-son".into()).stack_size(8 << 20).spawn(move || { if c.sortie == "essai" { essai(c, p, b); return; } #[cfg(windows)] crate::son::joue(c, p); #[cfg(not(windows))] { let _ = p.pret.send(Err("Pas de carte son ici.".into())); } }).map_err(|e| e.to_string())?;
        match vu.recv_timeout(Duration::from_secs(12)) { Ok(Ok(infos)) => {
            #[cfg(windows)] let guet = (choix.sortie != "essai").then(|| crate::son::guette(choix.sortie.clone(), avant, suit.clone(), remet.clone(), stop.clone(), tr.clone())).flatten(); #[cfg(not(windows))] let guet = None;
            Ok(Self { tx, tr, rx: Mutex::new(rr), stop, fil: Some(fil), micro: Mutex::new(None), boucle, choix, suit, remet, guet, banques: Mutex::default(), infos })
        } Ok(Err(e)) => { let _ = fil.join(); Err(e) } Err(_) => { stop.store(true, Relaxed); Err("La carte son ne répond pas.".into()) } }
    }
    /// Branche un micro (chaîne vide : celui de Windows par défaut) ou le débranche, sans interrompre la sortie.
    pub fn micro(&self, id: Option<&str>) -> Result<InfosMicro, String> {
        let mut m = self.micro.lock().map_err(|e| e.to_string())?; let _ = self.tx.send(Ordre::Micro(None)); *m = None; self.suit.store(false, Relaxed); let Some(id) = id else { return Ok(InfosMicro::default()) };
        if self.choix.sortie == "essai" { let n = self.infos.trames as usize; let _ = self.tx.send(Ordre::Micro(Some((self.boucle.clone(), 48000.0, n)))); return Ok(InfosMicro { ms: 10.0, nom: "Essai".into() }); }
        #[cfg(windows)] { let a = Arc::new(Anneau::default()); let stop = Arc::new(AtomicBool::new(false)); let ((sr, paquet, ms, nom), fil) = crate::son::micro(id.into(), self.choix.trames, a.clone(), stop.clone(), self.tr.clone())?; self.suit.store(id.is_empty(), Relaxed); *m = Some(Micro { stop, fil: Some(fil) }); let _ = self.tx.send(Ordre::Micro(Some((a, sr, paquet)))); Ok(InfosMicro { ms, nom }) }
        #[cfg(not(windows))] { let _ = (id, &self.tr); Err("Pas de micro ici.".into()) }
    }
    /// Les banques qui arrivent par bouts sont assemblées ici : le fil audio ne reçoit qu'une banque entière, sans rien copier.
    pub fn ordres(&self, v: Vec<Ordre>) { for o in v { let o = match o { Ordre::BanqueDebut(id, ch, sr, n) => { if let Ok(mut b) = self.banques.lock() { b.insert(id, (Bank { d: vec![0; n], ch, sr }, 0)); } continue; } Ordre::BanqueBout(id, i, d) => { let Ok(mut b) = self.banques.lock() else { continue }; let Some((k, fait)) = b.get_mut(&id) else { continue }; let n = k.d.len(); let i = i.min(n); let m = d.len().min(n - i); k.d[i..i + m].copy_from_slice(&d[..m]); *fait += m; if *fait < n { continue; } match b.remove(&id) { Some((k, _)) => Ordre::Banque(id, k), None => continue } } Ordre::Remet => { self.remet.store(true, Relaxed); continue; } o => o }; let _ = self.tx.send(o); } }
    /// Pareil, en remplaçant chaque plugin demandé par sa moitié audio.
    pub fn ordres_vst(&self, v: Vec<Ordre>, r: &Registre) { self.ordres(greffe(v, r)); }
    pub fn retours(&self) -> Vec<Retour> { self.rx.lock().map(|r| r.try_iter().take(4096).collect()).unwrap_or_default() }
}
impl Drop for Moteur { fn drop(&mut self) { if let Ok(mut m) = self.micro.lock() { *m = None; } self.stop.store(true, Relaxed); if let Some(f) = self.fil.take() { let _ = f.join(); } if let Some(f) = self.guet.take() { let _ = f.join(); } } }

pub fn greffe(v: Vec<Ordre>, r: &Registre) -> Vec<Ordre> { v.into_iter().map(|o| if let Ordre::Vst(n, id, at) = o { Ordre::Greffe(id, at, r.greffe(n)) } else { o }).collect() }

/// Résultat d'un export : les deux voies, la sonie et la vraie crête.
pub struct Rendu { pub l: Vec<f32>, pub r: Vec<f32>, pub lufs: f64, pub tp: f64 }
/// Export sans attendre la carte son, sur le fil qui appelle : même déroulé que `renderProject` dans `host.ts`. `avance` va de 0 à 1000.
pub fn rend(v: Vec<Ordre>, sr: f32, de: f64, n: usize, avance: &AtomicU32, stop: &AtomicBool) -> Result<Rendu, String> {
    if n == 0 || n > sr as usize * 3600 * 3 { return Err("Durée d’export refusée.".into()); } let mut c = Coeur::new(sr); let f = |n: &str, a: &[f64]| newlabs_dsp::ffi::appelle(n, a).unwrap_or(0.0); for o in v { c.ordre(o, &mut |_| {}); } f("snap", &[]); let lat = f("latency", &[]) as i64; f("seek", &[de]); f("play", &[0.0]); let (mut l, mut r) = (vec![0f32; n], vec![0f32; n]); let (mut a, mut b) = ([0f32; BLOCK], [0f32; BLOCK]); let mut q = -lat;
    while q < n as i64 { c.bloc(None, &mut a, &mut b, &mut |_| {}); let (s, m) = ((-q).max(0) as usize, (n as i64 - q).min(BLOCK as i64) as usize); if s < m { let d = q.max(0) as usize; l[d..d + m - s].copy_from_slice(&a[s..m]); r[d..d + m - s].copy_from_slice(&b[s..m]); } q += BLOCK as i64; if q & 0x3fff == 0 || q >= n as i64 { avance.store((q.max(0) as f64 / n as f64 * 1000.0) as u32, Relaxed); if stop.load(Relaxed) { return Err("annulé".into()); } } }
    Ok(Rendu { l, r, lufs: f("lufs_int", &[]), tp: f("true_peak", &[]) })
}

/// Moteur et file de sortie : le pilote demande le nombre d'échantillons qu'il veut, le moteur avance par blocs de 128.
pub struct Table { pub c: Coeur, l: Vec<f32>, r: Vec<f32>, lu: usize, suivi: Option<(Arc<Anneau>, Suivi, usize)>, t: f64, n: usize, /** La page a demandé le repos de la carte : elle ne joue plus rien. */ pub dort: bool }
impl Table {
    pub fn new(sr: f32) -> Self { let c = Coeur::new(sr); newlabs_dsp::ffi::appelle("set_repos", &[1.0]); Self { c, l: Vec::with_capacity(1 << 14), r: Vec::with_capacity(1 << 14), lu: 0, suivi: None, t: 0.0, n: 0, dort: false } }
    pub fn ordres(&mut self, p: &Prise) { let tx = &p.tx; for o in p.rx.try_iter() { if let Ordre::Micro(m) = o { self.suivi = m.map(|(a, sr, n)| (a, Suivi::new(sr, self.c.sr as f64, n), n)); continue; } if let Ordre::Veille(v) = o { self.dort = v; continue; } self.c.ordre(o, &mut |r| { let _ = tx.send(r); }); } }
    /// Donne `n` échantillons à `pose(i, gauche, droite)`.
    pub fn sort(&mut self, n: usize, p: &Prise, mut pose: impl FnMut(usize, f32, f32)) {
        let t0 = Instant::now(); let tx = &p.tx; while self.l.len() - self.lu < n { let mut e = ([0f32; BLOCK], [0f32; BLOCK]); let micro = if let Some((a, s, q)) = &mut self.suivi { self.c.attente(s.retard(a)); s.prend(a, &mut e.0, &mut e.1, *q); true } else { false }; let mut o = ([0f32; BLOCK], [0f32; BLOCK]); self.c.bloc(micro.then_some((&e.0[..], &e.1[..])), &mut o.0, &mut o.1, &mut |r| { let _ = tx.send(r); }); if self.lu > 8192 { self.l.drain(..self.lu); self.r.drain(..self.lu); self.lu = 0; } self.l.extend_from_slice(&o.0); self.r.extend_from_slice(&o.1); }
        for i in 0..n { pose(i, self.l[self.lu + i], self.r[self.lu + i]); } self.lu += n; if self.lu == self.l.len() { self.l.clear(); self.r.clear(); self.lu = 0; }
        self.t += t0.elapsed().as_secs_f64(); self.n += n; let s = self.n as f64 / self.c.sr as f64; if s >= 1.0 { self.c.charge((self.t / s) as f32); self.t = 0.0; self.n = 0; }
    }
}
/// Carte son imaginaire pour les essais automatiques : 48 kHz, et le micro entend la sortie 480 échantillons plus tard.
fn essai(c: Choix, p: Prise, boucle: Arc<Anneau>) {
    let n = c.trames.clamp(64, 4096) as usize; let mut t = Table::new(48000.0); let mut ligne = std::collections::VecDeque::from(vec![[0f32; 2]; 480]);
    let _ = p.pret.send(Ok(Infos { sr: 48000.0, trames: n as u32, sortie_ms: n as f64 / 48.0, exclusif: c.exclusif, nom: "Essai".into(), format: "essai".into() })); let mut t0 = Instant::now(); let mut k = 0u64;
    while !p.stop.load(Relaxed) { t.ordres(&p); if t.dort { std::thread::sleep(Duration::from_millis(5)); t0 = Instant::now(); k = 0; continue; } t.sort(n, &p, |_, l, r| ligne.push_back([l, r])); let m = ligne.len() - 480; if t.suivi.is_some() { boucle.pousse(ligne.drain(..m)); } else { ligne.drain(..m); } k += n as u64; let d = Duration::from_secs_f64(k as f64 / 48000.0); if let Some(x) = d.checked_sub(t0.elapsed()) { std::thread::sleep(x); } }
}

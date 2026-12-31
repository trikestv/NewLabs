//! Le rack côté son : la chaîne d'effets, traitée par blocs de 128 quels que soient ceux du logiciel. Rien ici n'alloue ni n'attend pendant la lecture.
use newlabs_dsp::{dsp::{db, Delay, BLOCK}, fx::{Ctx, Slot}}; use std::sync::{atomic::{AtomicBool, AtomicU32, AtomicUsize, Ordering::Relaxed}, mpsc::{Receiver, SyncSender}};
/// Places de la chaîne et réglages par effet : fixés une fois pour toutes, car un logiciel garde le numéro d'un réglage automatisé.
pub const PLACES: usize = 12; pub const REGLAGES: usize = 32; pub const PAS: u32 = 40; pub const DEBUT: u32 = 100;
/// Réglages du plugin entier.
pub const PASSE: u32 = 0; pub const DOSAGE: u32 = 1; pub const ENTREE: u32 = 2; pub const SORTIE: u32 = 3; pub const NB: usize = 4 + PLACES * (2 + REGLAGES);
/// Rang d'un réglage dans les tableaux, d'après son numéro public : 100 + place × 40, puis marche, dosage, réglages.
pub fn rang(id: u32) -> Option<usize> { if id < 4 { return Some(id as usize); } let k = id.checked_sub(DEBUT)?; let (s, q) = ((k / PAS) as usize, (k % PAS) as usize); (s < PLACES && q < 2 + REGLAGES).then(|| 4 + s * (2 + REGLAGES) + q) }
pub fn numero(rang: usize) -> u32 { if rang < 4 { rang as u32 } else { let k = rang - 4; DEBUT + (k / (2 + REGLAGES)) as u32 * PAS + (k % (2 + REGLAGES)) as u32 } }
/// Un effet quitte le fil qui l'a créé pour celui du son, et revient pour être détruit. Il n'est jamais utilisé par deux fils à la fois.
pub struct Colis<T>(pub T); unsafe impl<T> Send for Colis<T> {}
pub enum Place { /** Effet déjà là, à cette place. */ Garde(usize), Neuf(Slot) }
pub enum Ordre { Chaine(Colis<Vec<Place>>, /** Vecteur déjà réservé, pour ne rien allouer au changement. */ Colis<Vec<Slot>>), /** Rang, valeur réelle. */ Regle(usize, f32), Source(usize, i32), Regarde(i32) }
/// Ce que le son donne à la fenêtre, sans verrou.
pub struct Mesures { pub cr: [AtomicU32; 4], pub sonde: [AtomicU32; 2], pub spectre: Vec<AtomicU32>, pub si: AtomicUsize, pub retard: AtomicUsize, pub joue: AtomicBool, pub bpm: AtomicU32, /** Position dans le morceau, en temps (un `f64`). */ pub temps: std::sync::atomic::AtomicU64, /** Valeurs changées par le logiciel (automation) : normalisées, avec un drapeau par réglage. */ pub auto: Vec<(AtomicU32, AtomicBool)>, /** Calibration de la voix : tant que la page le demande, le son qui entre est gardé un instant (une seconde environ) pour qu'elle le lise. `prises` : nombre d'échantillons écrits depuis le début. */ pub capte: AtomicBool, pub micro: Vec<AtomicU32>, pub prises: AtomicUsize }
pub const MICRO: usize = 1 << 16;
impl Default for Mesures { fn default() -> Self { let z = || AtomicU32::new(0); Self { cr: [z(), z(), z(), z()], sonde: [z(), z()], spectre: (0..2048).map(|_| z()).collect(), si: AtomicUsize::new(0), retard: AtomicUsize::new(BLOCK), joue: AtomicBool::new(false), bpm: AtomicU32::new(120f32.to_bits()), temps: std::sync::atomic::AtomicU64::new(0), auto: (0..NB).map(|_| (z(), AtomicBool::new(false))).collect(), capte: AtomicBool::new(false), micro: (0..MICRO).map(|_| z()).collect(), prises: AtomicUsize::new(0) } } }
fn hausse(a: &AtomicU32, v: f32) { if v > f32::from_bits(a.load(Relaxed)) { a.store(v.to_bits(), Relaxed); } }

pub struct Temps { pub bpm: f32, pub beat: f64, pub joue: bool }
pub struct Rack { pub sr: f32, pub slots: Vec<Slot>, rx: Receiver<Ordre>, poubelle: SyncSender<Colis<(Vec<Slot>, Vec<Place>)>>, g: [f32; 4], c: [f32; 4], sec: [Delay; 2], regarde: i32, e: [[f32; BLOCK]; 4], s: [[f32; BLOCK]; 2], k: usize, moi: std::sync::Arc<Mesures>, /** Durée lue du bloc en cours, en échantillons depuis `beat`. */ t0: Temps }
impl Rack {
    pub fn new(sr: f32, rx: Receiver<Ordre>, poubelle: SyncSender<Colis<(Vec<Slot>, Vec<Place>)>>, moi: std::sync::Arc<Mesures>) -> Self { Self { sr, slots: Vec::with_capacity(PLACES), rx, poubelle, g: [0.0, 1.0, 1.0, 1.0], c: [0.0, 1.0, 1.0, 1.0], sec: [Delay::new(65536), Delay::new(65536)], regarde: -1, e: [[0.0; BLOCK]; 4], s: [[0.0; BLOCK]; 2], k: 0, moi, t0: Temps { bpm: 120.0, beat: 0.0, joue: false } } }
    /// Une valeur réelle arrive : de la fenêtre, ou du logiciel par son automation.
    pub fn regle(&mut self, r: usize, v: f32) { match r { 0 => self.g[0] = v, 1 => self.g[1] = v * 0.01, 2 | 3 => self.g[r] = db(v), _ => { let k = r - 4; let (s, q) = (k / (2 + REGLAGES), k % (2 + REGLAGES)); if let Some(x) = self.slots.get_mut(s) { match q { 0 => x.on = v > 0.5, 1 => x.mix = v * 0.01, _ => x.set(q - 2, v) } } } } }
    pub fn ecoute(&mut self) { while let Ok(o) = self.rx.try_recv() { match o {
        Ordre::Regle(r, v) => self.regle(r, v), Ordre::Source(s, sc) => if let Some(x) = self.slots.get_mut(s) { x.sc = sc; }, Ordre::Regarde(k) => self.regarde = k,
        Ordre::Chaine(Colis(mut p), Colis(mut neuf)) => { // chaque ancien effet gardé change de main ; le reste part à la poubelle, détruit par l'autre fil
            let mut vieux: [Option<Slot>; PLACES] = Default::default(); for (i, s) in self.slots.drain(..).enumerate() { if i < PLACES { vieux[i] = Some(s); } } for x in p.iter_mut() { match std::mem::replace(x, Place::Garde(usize::MAX)) { Place::Garde(i) => if let Some(s) = vieux.get_mut(i).and_then(|s| s.take()) { neuf.push(s); }, Place::Neuf(s) => neuf.push(s) } }
            let mut reste = std::mem::replace(&mut self.slots, neuf); for s in vieux.iter_mut() { if let Some(s) = s.take() { reste.push(s); } } let _ = self.poubelle.try_send(Colis((reste, p))); } } }
        self.moi.retard.store(self.retard(), Relaxed); }
    pub fn retard(&self) -> usize { BLOCK + self.slots.iter().map(|s| s.lat()).sum::<usize>() }
    /// Cale les réglages tout de suite, sans glissement : au chargement d'un projet.
    pub fn cale(&mut self) { self.c = self.g; for s in self.slots.iter_mut() { s.snap(); } }
    fn bloc(&mut self) {
        let k = 1.0 - (-1.0 / (0.006 * self.sr)).exp(); let [el, er, cl, cr] = &mut self.e; let mut pk = [0f32; 4]; let lat: usize = self.slots.iter().map(|s| s.lat()).sum::<usize>().min(65000); let mut sec = [[0f32; BLOCK]; 2];
        if self.moi.capte.load(Relaxed) { let w = self.moi.prises.load(Relaxed); for i in 0..BLOCK { self.moi.micro[(w + i) & (MICRO - 1)].store((0.5 * (el[i] + er[i])).to_bits(), Relaxed); } self.moi.prises.store(w + BLOCK, std::sync::atomic::Ordering::Release); }
        for i in 0..BLOCK { self.sec[0].push(el[i]); self.sec[1].push(er[i]); sec[0][i] = self.sec[0].at(lat); sec[1][i] = self.sec[1].at(lat); self.c[2] += (self.g[2] - self.c[2]) * k; el[i] *= self.c[2]; er[i] *= self.c[2]; pk[0] = pk[0].max(el[i].abs()); pk[1] = pk[1].max(er[i].abs()); }
        for (n, s) in self.slots.iter_mut().enumerate() { let cx = Ctx { sr: self.sr, bpm: self.t0.bpm, beat: self.t0.beat, playing: self.t0.joue, sc: (s.sc >= 0).then_some((&cl[..], &cr[..])) }; s.run(el, er, &cx); if self.regarde == n as i32 { let p = s.probe(); for q in 0..2 { self.moi.sonde[q].store(p[q].to_bits(), Relaxed); } Self::spectre(&self.moi, el, er); } }
        for i in 0..BLOCK { for q in 0..4 { if q != 2 { self.c[q] += (self.g[q] - self.c[q]) * k; } } let (d, o) = (self.c[1], self.c[3]); let (a, b) = (sec[0][i], sec[1][i]); let (x, y) = ((a + (el[i] - a) * d) * o, (b + (er[i] - b) * d) * o); let p = self.c[0]; let (x, y) = (x + (a - x) * p, y + (b - y) * p); self.s[0][i] = if x.is_finite() { x } else { 0.0 }; self.s[1][i] = if y.is_finite() { y } else { 0.0 }; pk[2] = pk[2].max(self.s[0][i].abs()); pk[3] = pk[3].max(self.s[1][i].abs()); }
        if self.regarde < 0 { let [a, b] = &self.s; Self::spectre(&self.moi, a, b); } for q in 0..4 { hausse(&self.moi.cr[q], pk[q]); }
    }
    fn spectre(m: &Mesures, l: &[f32], r: &[f32]) { let mut i = m.si.load(Relaxed); for (a, b) in l.iter().zip(r) { m.spectre[i & 2047].store((0.5 * (a + b)).to_bits(), Relaxed); i += 1; } m.si.store(i & 2047, Relaxed); }
    /// Des blocs de n'importe quelle taille, avec 128 échantillons de retard. `t` : position musicale au premier échantillon.
    pub fn traite(&mut self, el: &[f32], er: &[f32], sc: Option<(&[f32], &[f32])>, sl: &mut [f32], sr: &mut [f32], t: Temps) {
        let n = sl.len(); let par = t.bpm as f64 / 60.0 / self.sr as f64; self.moi.joue.store(t.joue, Relaxed); self.moi.bpm.store(t.bpm.to_bits(), Relaxed); self.moi.temps.store(t.beat.to_bits(), Relaxed); let mut i = 0;
        while i < n { let m = (BLOCK - self.k).min(n - i); let k = self.k; self.e[0][k..k + m].copy_from_slice(&el[i..i + m]); self.e[1][k..k + m].copy_from_slice(&er[i..i + m]); match sc { Some((a, b)) => { self.e[2][k..k + m].copy_from_slice(&a[i..i + m]); self.e[3][k..k + m].copy_from_slice(&b[i..i + m]); } None => { self.e[2][k..k + m].fill(0.0); self.e[3][k..k + m].fill(0.0); } }
            sl[i..i + m].copy_from_slice(&self.s[0][k..k + m]); sr[i..i + m].copy_from_slice(&self.s[1][k..k + m]); self.k += m; i += m; if self.k == BLOCK { self.k = 0; self.t0 = Temps { bpm: t.bpm, beat: (t.beat + (i as f64 - BLOCK as f64) * par).max(0.0), joue: t.joue }; self.bloc(); } }
    }
    /// Bornes d'un réglage, lues dans la chaîne en place : le fil du son ne prend jamais de verrou.
    pub fn borne(&self, r: usize) -> Option<crate::modele::Borne> { use crate::modele::{Borne, DB, PC, TOUT}; if r < 4 { return Some([TOUT, PC, DB, DB][r]); } let k = r - 4; let d = &newlabs_dsp::fx::catalog()[self.slots.get(k / (2 + REGLAGES))?.ty]; match k % (2 + REGLAGES) { 0 => Some(TOUT), 1 => Some(PC), q => d.ps.get(q - 2).map(|p| Borne { min: p.min, max: p.max, def: p.def, t: p.t }) } }
    /// Rend la file des ordres, pour repartir à une autre fréquence.
    pub fn defait(self) -> Receiver<Ordre> { self.rx }
    pub fn vide(&mut self) { self.e = [[0.0; BLOCK]; 4]; self.s = [[0.0; BLOCK]; 2]; self.k = 0; self.sec = [Delay::new(65536), Delay::new(65536)]; }
}

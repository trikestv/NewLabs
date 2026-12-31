//! Ce que le plugin sait de lui-même : la chaîne telle que la page l'écrit, les réglages vus par le logiciel, et la sauvegarde dans le projet.
use crate::rack::*; use newlabs_dsp::fx::{catalog, find, Slot, MAXP}; use serde::{Deserialize, Serialize}; use std::{collections::BTreeMap, sync::{atomic::Ordering::Relaxed, mpsc::{Receiver, Sender}, Arc, Mutex}};
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)] pub struct Effet { pub uid: String, pub id: String, #[serde(default = "oui")] pub on: bool, pub mix: f32, #[serde(default = "moins")] pub sc: i32, #[serde(default)] pub p: BTreeMap<String, f32> }
fn oui() -> bool { true } fn moins() -> i32 { -1 } fn cent() -> f32 { 100.0 }
/// Ce qui est gardé dans le projet du logiciel. `pre` : nom du preset, écrit comme dans l'application.
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)] pub struct Etat { #[serde(default)] pub fx: Vec<Effet>, #[serde(default)] pub pre: Option<String>, #[serde(default = "cent")] pub dosage: f32, #[serde(default)] pub entree: f32, #[serde(default)] pub sortie: f32, #[serde(default)] pub passe: bool }
impl Default for Etat { fn default() -> Self { Self { fx: vec![], pre: None, dosage: 100.0, entree: 0.0, sortie: 0.0, passe: false } } }
/// Bornes d'un réglage : minimum, maximum, défaut, échelle (0 linéaire, 1 logarithmique, 2 et plus : par crans).
#[derive(Clone, Copy, Debug)] pub struct Borne { pub min: f32, pub max: f32, pub def: f32, pub t: u8 }
impl Borne {
    pub fn vers(&self, v: f32) -> f64 { let v = v.clamp(self.min, self.max); if self.max <= self.min { return 0.0; } (if self.t == 1 && self.min > 0.0 { (v / self.min).ln() / (self.max / self.min).ln() } else { (v - self.min) / (self.max - self.min) }) as f64 }
    pub fn de(&self, n: f64) -> f32 { let n = n.clamp(0.0, 1.0) as f32; let v = if self.t == 1 && self.min > 0.0 { self.min * (self.max / self.min).powf(n) } else { self.min + (self.max - self.min) * n }; if self.t >= 2 && !self.cache() { v.round() } else { v } }
    /// Réglage que seule la page écrit (le profil de voix) : le logiciel ne le montre pas et n'y touche pas.
    pub fn cache(&self) -> bool { self.t == 6 }
    pub fn crans(&self) -> i32 { if self.t >= 2 && !self.cache() { (self.max - self.min).round() as i32 } else { 0 } }
}
pub const PC: Borne = Borne { min: 0.0, max: 100.0, def: 100.0, t: 0 }; pub const DB: Borne = Borne { min: -24.0, max: 24.0, def: 0.0, t: 0 }; pub const TOUT: Borne = Borne { min: 0.0, max: 1.0, def: 0.0, t: 3 };
/// Le retard, les noms ou les valeurs ont changé d'un coup : le logiciel doit relire.
#[derive(Default, Clone, Copy, Debug, PartialEq)] pub struct Suite { pub noms: bool, pub retard: bool }

pub struct Modele { pub e: Etat, sr: f32, tx: Sender<Ordre>, dit: usize, regarde: i32 }
pub struct Partage { pub m: Mutex<Modele>, pub mes: Arc<Mesures>, poubelle: Mutex<Receiver<Colis<(Vec<Slot>, Vec<Place>)>>> }
impl Partage {
    pub fn new(tx: Sender<Ordre>, poubelle: Receiver<Colis<(Vec<Slot>, Vec<Place>)>>, mes: Arc<Mesures>) -> Self { Self { m: Mutex::new(Modele { e: Etat::default(), sr: 0.0, tx, dit: 128, regarde: -1 }), mes, poubelle: Mutex::new(poubelle) } }
    fn verrou(&self) -> std::sync::MutexGuard<'_, Modele> { self.m.lock().unwrap_or_else(|e| e.into_inner()) }
    /// Reprend ce que l'automation a changé, et détruit les effets que le fil du son a rendus. Renvoie les réglages changés.
    pub fn absorbe(&self) -> Vec<(usize, f32)> { if let Ok(p) = self.poubelle.lock() { while p.try_recv().is_ok() {} } let mut m = self.verrou(); let mut o = vec![]; for (r, (v, neuf)) in self.mes.auto.iter().enumerate() { if neuf.swap(false, Relaxed) { if let Some(b) = m.borne(r) { let x = b.de(f32::from_bits(v.load(Relaxed)) as f64); /* le logiciel renvoie parfois ce qu'on vient de lui dire, à un arrondi près */ if m.lis(r).is_none_or(|a| (a - x).abs() > (b.max - b.min) * 1e-5) { m.pose(r, x); o.push((r, x)); } } } } o }
    pub fn etat(&self) -> Etat { self.absorbe(); self.verrou().e.clone() }
    /// Remplace tout : ouverture d'un projet du logiciel, ou nouvelle chaîne écrite par la page. Les effets gardés (même `uid`) continuent sans coupure.
    pub fn remplace(&self, e: Etat, cale: bool) -> (Vec<(usize, f32)>, Suite) { if !cale { self.absorbe(); } else { for a in &self.mes.auto { a.1.store(false, Relaxed); } } self.verrou().remplace(e, cale) }
    /// Ce que la page vient de bouger, et rien d'autre : une automation qui joue ailleurs dans la chaîne n'est pas dérangée. Renvoie les réglages vraiment changés.
    pub fn regle(&self, l: &[(usize, f32)], pre: Option<String>, sc: &[i32]) -> Vec<(usize, f32)> { self.absorbe(); let mut m = self.verrou(); let mut o = vec![]; for &(r, v) in l { let Some(b) = m.borne(r) else { continue }; if !v.is_finite() { continue; } let v = v.clamp(b.min, b.max); if m.lis(r) != Some(v) { m.pose(r, v); let _ = m.tx.send(Ordre::Regle(r, v)); o.push((r, v)); } } m.e.pre = pre.filter(|p| p.len() <= 200); for (i, s) in sc.iter().enumerate().take(m.e.fx.len()) { let s = if *s == 1 { 1 } else { -1 }; if m.e.fx[i].sc != s { m.e.fx[i].sc = s; let _ = m.tx.send(Ordre::Source(i, s)); } } o }
    pub fn sr(&self) -> f32 { self.verrou().sr }
    /// Le logiciel prépare le plugin : le rack repart de zéro, donc toute la chaîne lui est renvoyée, même si la fréquence n'a pas changé. C'est ce qui arrive au début et à la fin d'un rendu.
    pub fn frequence(&self, sr: f32) { self.absorbe(); let mut m = self.verrou(); m.sr = sr; m.envoie(&[]); }
    pub fn regarde(&self, uid: Option<&str>) { let mut m = self.verrou(); let k = uid.and_then(|u| m.e.fx.iter().position(|f| f.uid == u)).map_or(-1, |i| i as i32); if k != m.regarde { m.regarde = k; let _ = m.tx.send(Ordre::Regarde(k)); } }
    pub fn borne(&self, r: usize) -> Option<Borne> { self.verrou().borne(r) } pub fn lis(&self, r: usize) -> Option<f32> { self.absorbe(); self.verrou().lis(r) }
    pub fn nom(&self, r: usize) -> String { self.verrou().nom(r) } pub fn texte(&self, r: usize, v: f32) -> String { self.verrou().texte(r, v) } pub fn lie(&self, r: usize) -> bool { self.verrou().borne(r).is_some() }
    /// Une valeur venue du logiciel par sa fenêtre, hors lecture.
    pub fn ecris(&self, r: usize, v: f32) { let mut m = self.verrou(); m.pose(r, v); let _ = m.tx.send(Ordre::Regle(r, v)); }
    /// Vrai si le retard annoncé n'est plus le bon.
    pub fn retard_change(&self) -> bool { let n = self.mes.retard.load(Relaxed); let mut m = self.verrou(); let c = n != m.dit; m.dit = n; c }
}
impl Modele {
    fn place(r: usize) -> Option<(usize, usize)> { (r >= 4).then(|| ((r - 4) / (2 + REGLAGES), (r - 4) % (2 + REGLAGES))) }
    pub fn borne(&self, r: usize) -> Option<Borne> { let Some((s, q)) = Self::place(r) else { return Some([TOUT, PC, DB, DB][r]); }; let d = &catalog()[find(&self.e.fx.get(s)?.id)?]; match q { 0 => Some(Borne { def: 1.0, ..TOUT }), 1 => Some(Borne { def: d.mix, ..PC }), _ => d.ps.get(q - 2).map(|p| Borne { min: p.min, max: p.max, def: p.def, t: p.t }) } }
    pub fn lis(&self, r: usize) -> Option<f32> { let Some((s, q)) = Self::place(r) else { return Some([self.e.passe as u8 as f32, self.e.dosage, self.e.entree, self.e.sortie][r]); }; let f = self.e.fx.get(s)?; match q { 0 => Some(f.on as u8 as f32), 1 => Some(f.mix), _ => { let p = catalog()[find(&f.id)?].ps.get(q - 2)?; Some(f.p.get(p.k).copied().unwrap_or(p.def)) } } }
    fn pose(&mut self, r: usize, v: f32) { let Some((s, q)) = Self::place(r) else { match r { 0 => self.e.passe = v > 0.5, 1 => self.e.dosage = v, 2 => self.e.entree = v, _ => self.e.sortie = v } return; }; let Some(f) = self.e.fx.get_mut(s) else { return }; match q { 0 => f.on = v > 0.5, 1 => f.mix = v, _ => if let Some(p) = find(&f.id).and_then(|t| catalog()[t].ps.get(q - 2)) { f.p.insert(p.k.into(), v); } } }
    pub fn nom(&self, r: usize) -> String { let Some((s, q)) = Self::place(r) else { return ["Contourner", "Dosage", "Entrée", "Sortie"][r].into(); }; let Some(d) = self.e.fx.get(s).and_then(|f| find(&f.id)).map(|t| &catalog()[t]) else { return format!("Effet {}, réglage {}", s + 1, q + 1); }; let x = match q { 0 => "Marche", 1 => "Dosage", _ => d.ps.get(q - 2).map_or("libre", |p| p.fr) }; format!("{} {} : {}", s + 1, d.fr, x) }
    pub fn texte(&self, r: usize, v: f32) -> String { let u = match Self::place(r) { None => ["", "%", "dB", "dB"][r], Some((_, 0)) => "", Some((_, 1)) => "%", Some((s, q)) => self.e.fx.get(s).and_then(|f| find(&f.id)).and_then(|t| catalog()[t].ps.get(q - 2)).map_or("", |p| if p.t == 2 { p.unit.split('|').nth(v.round() as usize).unwrap_or("") } else { p.unit }) }; let t = self.borne(r).map_or(0, |b| b.t); if t == 2 { return u.into(); } if t == 3 { return if v > 0.5 { "Oui" } else { "Non" }.into(); } if t == 4 { return format!("{}", v.round()); } let n = if v.abs() >= 100.0 { 0 } else if v.abs() >= 10.0 { 1 } else { 2 }; format!("{v:.n$} {u}").trim_end().replace('.', ",") }
    /// Une chaîne venue de la page ou d'un projet : effets inconnus et valeurs folles écartés.
    fn propre(mut e: Etat) -> Etat { e.fx.retain(|f| find(&f.id).is_some()); e.fx.truncate(PLACES); let mut vus = std::collections::HashSet::new(); for (i, f) in e.fx.iter_mut().enumerate() { if f.uid.is_empty() || f.uid.len() > 60 || !vus.insert(f.uid.clone()) { f.uid = format!("p{i}-{}", vus.len()); vus.insert(f.uid.clone()); } let d = &catalog()[find(&f.id).unwrap()]; f.mix = if f.mix.is_finite() { f.mix.clamp(0.0, 100.0) } else { d.mix }; f.p.retain(|k, v| v.is_finite() && d.ps.iter().any(|p| p.k == k)); for p in d.ps.iter() { if let Some(v) = f.p.get_mut(p.k) { *v = v.clamp(p.min, p.max); } } if f.sc != 1 { f.sc = -1; } } let b = |v: f32, a: f32, z: f32, d: f32| if v.is_finite() { v.clamp(a, z) } else { d }; e.dosage = b(e.dosage, 0.0, 100.0, 100.0); e.entree = b(e.entree, -24.0, 24.0, 0.0); e.sortie = b(e.sortie, -24.0, 24.0, 0.0); if e.pre.as_ref().is_some_and(|p| p.len() > 200) { e.pre = None; } e }
    fn remplace(&mut self, e: Etat, cale: bool) -> (Vec<(usize, f32)>, Suite) {
        let e = Self::propre(e); let meme = !cale && e.fx.len() == self.e.fx.len() && e.fx.iter().zip(&self.e.fx).all(|(a, b)| a.uid == b.uid && a.id == b.id); let avant: Vec<Option<f32>> = if meme { (0..NB).map(|r| self.lis(r)).collect() } else { vec![] }; let vieux: Vec<(String, String)> = self.e.fx.iter().map(|f| (f.uid.clone(), f.id.clone())).collect(); let sc: Vec<i32> = self.e.fx.iter().map(|f| f.sc).collect(); self.e = e;
        if meme { let mut o = vec![]; for (r, a) in avant.iter().enumerate() { if let Some(v) = self.lis(r) { if a.is_none_or(|a| (a - v).abs() > 1e-6) { let _ = self.tx.send(Ordre::Regle(r, v)); o.push((r, v)); } } } for (i, f) in self.e.fx.iter().enumerate() { if f.sc != sc[i] { let _ = self.tx.send(Ordre::Source(i, f.sc)); } } return (o, Suite::default()); }
        self.envoie(if cale { &[] } else { &vieux }); (vec![], Suite { noms: true, retard: true })
    }
    /// Construit la chaîne pour le fil du son. Les effets déjà là sont repris par leur place.
    fn envoie(&mut self, vieux: &[(String, String)]) { if self.sr <= 0.0 { return; } let places: Vec<Place> = self.e.fx.iter().map(|f| match vieux.iter().position(|(u, id)| *u == f.uid && *id == f.id) { Some(i) => Place::Garde(i), None => { let ty = find(&f.id).unwrap(); let mut s = Slot::new(ty, self.sr); for (i, p) in catalog()[ty].ps.iter().enumerate().take(MAXP) { s.set(i, f.p.get(p.k).copied().unwrap_or(p.def)); } s.on = f.on; s.mix = f.mix * 0.01; s.sc = f.sc; s.snap(); Place::Neuf(s) } }).collect();
        let _ = self.tx.send(Ordre::Chaine(Colis(places), Colis(Vec::with_capacity(PLACES)))); for r in 0..NB { if let Some(v) = self.lis(r) { let _ = self.tx.send(Ordre::Regle(r, v)); } } let _ = self.tx.send(Ordre::Regarde(self.regarde)); }
}
/// Spectre de ce que la page regarde, en décibels, 1024 valeurs.
pub fn spectre(m: &Mesures) -> Vec<f32> { let f = newlabs_dsp::dsp::Fft::new(2048); let s = m.si.load(Relaxed); let mut re: Vec<f32> = (0..2048).map(|i| f32::from_bits(m.spectre[(s + i) & 2047].load(Relaxed)) * (0.5 - 0.5 * (std::f32::consts::TAU * i as f32 / 2048.0).cos())).collect(); let mut im = vec![0.0; 2048]; f.run(&mut re, &mut im, false); (0..1024).map(|k| newlabs_dsp::dsp::to_db((re[k] * re[k] + im[k] * im[k]).sqrt() / 512.0).max(-120.0)).collect() }
/// Le spectre en 24 bandes de même largeur à l'oreille, de 50 Hz à 14 kHz, de 0 à 99 : ce que la mascotte écoute. Les aigus, toujours plus faibles dans un morceau, sont remontés de 2,5 dB par octave.
pub fn bandes(x: &[f32], sr: f32) -> [u8; 24] { let sr = if sr > 0.0 { sr } else { 48000.0 }; let f = |i: usize| 50.0 * 280f32.powf(i as f32 / 24.0); std::array::from_fn(|i| { let (a, b) = (f(i), f(i + 1)); let p = |h: f32| h * 2.0 * x.len() as f32 / sr; let u = (p(a).round() as usize).clamp(1, x.len() - 1); let w = (p(b).round() as usize).clamp(u + 1, x.len()); let m = x[u..w].iter().fold(-120f32, |m, v| m.max(*v)) + 2.5 * (a / 200.0).log2(); ((m + 70.0) * 1.8).clamp(0.0, 99.0) as u8 }) }

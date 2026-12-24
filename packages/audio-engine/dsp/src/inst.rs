//! Instruments : synthé soustractif, additif, corde pincée, batterie synthétisée, sampler.
use crate::dsp::*;
use std::f32::consts::{PI, TAU};
use std::rc::Rc;

pub struct Sample { pub ch: Vec<Vec<f32>>, pub sr: f32 }
impl Sample {
    pub fn len(&self) -> usize { self.ch.first().map_or(0, |c| c.len()) }
    #[inline] pub fn get(&self, c: usize, i: i64) -> f32 { let b = &self.ch[c.min(self.ch.len() - 1)]; if i >= 0 && (i as usize) < b.len() { b[i as usize] } else { 0.0 } }
    #[inline] pub fn read(&self, c: usize, p: f64) -> f32 {
        let k = p.floor(); let f = (p - k) as f32; let k = k as i64; if f < 1e-6 { return self.get(c, k); }
        let (y0, y1, y2, y3) = (self.get(c, k - 1), self.get(c, k), self.get(c, k + 1), self.get(c, k + 2));
        let c1 = 0.5 * (y2 - y0); let c2 = y0 - 2.5 * y1 + 2.0 * y2 - 0.5 * y3; let c3 = 0.5 * (y3 - y0) + 1.5 * (y1 - y2); ((c3 * f + c2) * f + c1) * f + y1
    }
}

/// Banque d'enregistrements réels, en 16 bits entrelacés pour ménager la mémoire.
pub struct Bank { pub d: Vec<i16>, pub ch: usize, pub sr: f32 }
impl Bank {
    #[inline] fn at(&self, i: i64, c: usize) -> f32 { let k = i * self.ch as i64 + c as i64; if k >= 0 && (k as usize) < self.d.len() { self.d[k as usize] as f32 * (1.0 / 32768.0) } else { 0.0 } }
    #[inline] pub fn read(&self, p: f64, c: usize) -> f32 { let c = c.min(self.ch - 1); let k = p.floor(); let f = (p - k) as f32; let k = k as i64; let (y0, y1, y2, y3) = (self.at(k - 1, c), self.at(k, c), self.at(k + 1, c), self.at(k + 2, c)); let c1 = 0.5 * (y2 - y0); let c2 = y0 - 2.5 * y1 + 2.0 * y2 - 0.5 * y3; let c3 = 0.5 * (y3 - y0) + 1.5 * (y1 - y2); ((c3 * f + c2) * f + c1) * f + y1 }
}
/// Zone : portion de banque jouée pour une plage de notes et de vélocités. `rr` : variante en alternance, `rel` : bruit de relâchement.
#[derive(Clone, Copy, Default)] pub struct Zone { pub a: f64, pub b: f64, pub root: f32, pub lo: u8, pub hi: u8, pub v0: f32, pub v1: f32, pub rr: u8, pub ls: f64, pub le: f64, pub rel: bool, pub g: f32 }
/// Choisit la zone : couche de vélocité, puis variante différente de la précédente.
fn pick(z: &[Zone], n: u8, vel: f32, seq: u32, last: Option<usize>, same: bool) -> Option<usize> {
    let v = vel.clamp(0.01, 1.0); let mut c = [0usize; 12]; let mut k = 0; for (i, q) in z.iter().enumerate() { if !q.rel && n >= q.lo && n <= q.hi && v > q.v0 && v <= q.v1 && k < 12 { c[k] = i; k += 1; } }
    if k > 1 { return Some(c[seq as usize % k]); } if k == 0 { return z.iter().enumerate().filter(|(_, q)| !q.rel && n >= q.lo && n <= q.hi).map(|(i, _)| i).next(); }
    // Une seule prise : sur une note répétée, on emprunte la prise voisine pour éviter l'effet mitraillette.
    if same && last == Some(c[0]) { let m = z[c[0]]; let mut b = (4.6f32, None); for (i, q) in z.iter().enumerate() { let d = (q.root - n as f32).abs(); if i != c[0] && !q.rel && q.v0 == m.v0 && q.v1 == m.v1 && (q.le > 0.0) == (m.le > 0.0) && d < b.0 { b = (d, Some(i)); } } if b.1.is_some() { return b.1; } } Some(c[0])
}

/// Réglages : attaque, déclin, tenue, relâchement, coupure, résonance, env→filtre, désaccord, drive, glissé, vibrato, volume.
pub const SP: [(&str, &str, &str, f32, f32, &str, u8); 13] = [("att", "Attaque", "Attack", 0.5, 4000.0, "ms", 1), ("dec", "Déclin", "Decay", 5.0, 8000.0, "ms", 1), ("sus", "Tenue", "Sustain", 0.0, 100.0, "%", 0), ("rel", "Relâchement", "Release", 5.0, 6000.0, "ms", 1),
    ("cut", "Coupure", "Cutoff", 40.0, 18000.0, "Hz", 1), ("res", "Résonance", "Resonance", 0.0, 100.0, "%", 0), ("env", "Enveloppe filtre", "Filter env", -100.0, 100.0, "%", 0), ("det", "Désaccord", "Detune", 0.0, 50.0, "cents", 0),
    ("drv", "Drive", "Drive", 0.0, 100.0, "%", 0), ("gli", "Glissé", "Glide", 0.0, 500.0, "ms", 0), ("vib", "Vibrato", "Vibrato", 0.0, 100.0, "%", 0), ("vol", "Volume", "Volume", -24.0, 12.0, "dB", 0), ("room", "Pièce", "Room", 0.0, 100.0, "%", 0)];
#[derive(Clone, Copy)]
pub struct Patch { pub id: &'static str, pub fr: &'static str, pub en: &'static str, pub cat: &'static str, eng: u8, w: [u8; 2], mix: f32, semi: f32, uni: usize, noise: f32, penv: f32, pub p: [f32; 12] }
const fn pt(id: &'static str, fr: &'static str, en: &'static str, cat: &'static str, eng: u8, w: [u8; 2], mix: f32, semi: f32, uni: usize, noise: f32, penv: f32, p: [f32; 12]) -> Patch { Patch { id, fr, en, cat, eng, w, mix, semi, uni, noise, penv, p } }
// eng : 0 soustractif, 1 additif (w[0] = table), 2 corde pincée. Ondes : 0 sinus, 1 triangle, 2 scie, 3 carré, 4 impulsion.
pub const PATCHES: [Patch; 46] = [
    pt("piano", "Piano à queue", "Grand piano", "keys", 1, [0, 0], 0.0, 0.0, 1, 0.3, 0.0, [0.5, 8000.0, 100.0, 240.0, 18000.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, -5.0]),
    pt("piano_soft", "Piano feutré", "Felt piano", "keys", 1, [1, 0], 0.0, 0.0, 1, 0.5, 0.0, [0.5, 8000.0, 100.0, 300.0, 3400.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, -5.0]),
    pt("epiano", "Piano électrique", "Electric piano", "keys", 1, [2, 0], 0.0, 0.0, 1, 0.0, 0.0, [0.5, 8000.0, 100.0, 220.0, 18000.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0]),
    pt("organ", "Orgue d'église", "Pipe organ", "keys", 1, [3, 0], 0.0, 0.0, 1, 0.0, 0.0, [8.0, 8000.0, 100.0, 160.0, 18000.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, -4.0]),
    pt("bell", "Cloches", "Bells", "keys", 1, [4, 0], 0.0, 0.0, 1, 0.0, 0.0, [1.0, 8000.0, 100.0, 900.0, 12000.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, -3.0]),
    pt("marimba", "Marimba", "Marimba", "keys", 1, [5, 0], 0.0, 0.0, 1, 0.2, 0.0, [0.5, 8000.0, 100.0, 700.0, 18000.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, -1.0]),
    pt("bass808", "Basse 808", "808 bass", "bass", 0, [0, 1], 0.12, 0.0, 1, 0.0, 14.0, [1.0, 2600.0, 0.0, 120.0, 5000.0, 0.0, 0.0, 0.0, 28.0, 45.0, 0.0, 3.0]),
    pt("bass_sub", "Sub", "Sub", "bass", 0, [0, 0], 0.0, 0.0, 1, 0.0, 0.0, [4.0, 1000.0, 100.0, 80.0, 2000.0, 0.0, 0.0, 0.0, 5.0, 20.0, 0.0, 2.0]),
    pt("bass_analog", "Basse analogique", "Analog bass", "bass", 0, [2, 3], 0.5, -12.0, 1, 0.0, 0.0, [2.0, 350.0, 45.0, 90.0, 320.0, 30.0, 55.0, 6.0, 20.0, 0.0, 0.0, 0.0]),
    pt("bass_reese", "Basse reese", "Reese bass", "bass", 0, [2, 2], 0.6, -12.0, 3, 0.0, 0.0, [8.0, 800.0, 100.0, 120.0, 700.0, 12.0, 10.0, 28.0, 30.0, 30.0, 0.0, -2.0]),
    pt("bass_pluck", "Basse électrique", "Electric bass", "bass", 2, [1, 0], 0.0, 0.0, 1, 0.0, 0.0, [0.5, 8000.0, 100.0, 90.0, 3600.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, -1.0]),
    pt("strings", "Section de cordes", "String section", "strings", 0, [2, 2], 0.5, 0.0, 5, 0.01, 0.0, [45.0, 8000.0, 100.0, 460.0, 18000.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, -3.0]),
    pt("strings_stac", "Cordes staccato", "Staccato strings", "strings", 0, [2, 2], 0.5, 12.0, 4, 0.03, 0.0, [3.0, 8000.0, 100.0, 300.0, 18000.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, -4.0]),
    pt("guitar", "Guitare nylon", "Nylon guitar", "guitar", 2, [0, 0], 0.0, 0.0, 1, 0.0, 0.0, [0.5, 8000.0, 100.0, 200.0, 18000.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, -1.0]),
    pt("guitar_steel", "Guitare folk", "Steel guitar", "guitar", 2, [2, 0], 0.0, 0.0, 1, 0.0, 0.0, [0.5, 8000.0, 100.0, 220.0, 18000.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, -5.0]),
    pt("guitar_drive", "Guitare saturée", "Driven guitar", "guitar", 2, [2, 0], 0.0, 0.0, 1, 0.0, 0.0, [0.5, 8000.0, 100.0, 130.0, 4300.0, 0.0, 0.0, 0.0, 88.0, 0.0, 0.0, -3.0]),
    pt("pad_warm", "Pad chaud", "Warm pad", "pad", 0, [2, 1], 0.5, -12.0, 4, 0.0, 0.0, [700.0, 2000.0, 90.0, 1400.0, 1100.0, 8.0, 15.0, 14.0, 0.0, 0.0, 8.0, -4.0]),
    pt("pad_air", "Pad aérien", "Airy pad", "pad", 0, [1, 2], 0.35, 12.0, 5, 0.06, 0.0, [900.0, 2000.0, 90.0, 1800.0, 4200.0, 5.0, -10.0, 20.0, 0.0, 0.0, 12.0, -4.0]),
    pt("choir", "Chœur synthé", "Synth choir", "pad", 0, [4, 2], 0.3, 0.0, 5, 0.05, 0.0, [350.0, 2000.0, 90.0, 800.0, 1500.0, 45.0, 0.0, 18.0, 0.0, 0.0, 22.0, -5.0]),
    pt("lead_saw", "Lead scie", "Saw lead", "lead", 0, [2, 2], 0.5, 0.0, 5, 0.0, 0.0, [4.0, 700.0, 80.0, 160.0, 7500.0, 8.0, 10.0, 18.0, 8.0, 0.0, 10.0, -6.0]),
    pt("lead_square", "Lead carré", "Square lead", "lead", 0, [3, 0], 0.2, -12.0, 1, 0.0, 0.0, [3.0, 500.0, 75.0, 100.0, 5000.0, 10.0, 15.0, 5.0, 5.0, 40.0, 18.0, -5.0]),
    pt("lead_flute", "Flûte traversière", "Flute", "wind", 0, [1, 0], 0.4, 12.0, 1, 0.05, 0.0, [12.0, 8000.0, 100.0, 160.0, 18000.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 1.0]),
    pt("lead_dark", "Lead sombre", "Dark lead", "lead", 0, [2, 4], 0.4, 0.0, 2, 0.0, 0.0, [6.0, 600.0, 60.0, 220.0, 1300.0, 25.0, 40.0, 10.0, 18.0, 50.0, 12.0, -3.0]),
    pt("pluck", "Pluck", "Pluck", "synth", 0, [2, 3], 0.4, 0.0, 3, 0.0, 0.0, [1.0, 280.0, 0.0, 220.0, 900.0, 18.0, 75.0, 12.0, 0.0, 0.0, 0.0, -1.0]),
    pt("pluck_glass", "Pluck verre", "Glass pluck", "synth", 1, [6, 0], 0.0, 0.0, 1, 0.0, 0.0, [1.0, 8000.0, 100.0, 400.0, 14000.0, 0.0, 0.0, 6.0, 0.0, 0.0, 0.0, -2.0]),
    pt("brass", "Section de cuivres", "Brass section", "wind", 0, [2, 2], 0.5, 0.0, 3, 0.0, 0.0, [8.0, 8000.0, 100.0, 180.0, 18000.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, -3.0]),
    pt("violin", "Violon solo", "Solo violin", "strings", 0, [2, 2], 0.3, 0.0, 2, 0.01, 0.0, [25.0, 8000.0, 100.0, 220.0, 18000.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, -2.0]),
    pt("cello", "Violoncelles", "Cellos", "strings", 0, [2, 2], 0.4, 0.0, 4, 0.01, 0.0, [40.0, 8000.0, 100.0, 420.0, 18000.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, -4.0]),
    pt("pizzicato", "Cordes pizzicato", "Pizzicato strings", "strings", 2, [0, 0], 0.0, 0.0, 1, 0.0, 0.0, [0.5, 8000.0, 100.0, 400.0, 18000.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, -5.0]),
    pt("harp", "Harpe", "Harp", "strings", 2, [0, 0], 0.0, 0.0, 1, 0.0, 0.0, [0.5, 8000.0, 100.0, 900.0, 18000.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, -3.0]),
    pt("contrabass", "Contrebasse", "Double bass", "bass", 2, [1, 0], 0.0, 0.0, 1, 0.0, 0.0, [0.5, 8000.0, 100.0, 110.0, 18000.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, -2.0]),
    pt("guitar_clean", "Guitare électrique", "Electric guitar", "guitar", 2, [2, 0], 0.0, 0.0, 1, 0.0, 0.0, [0.5, 8000.0, 100.0, 150.0, 6500.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, -1.0]),
    pt("trumpet", "Trompette", "Trumpet", "wind", 0, [2, 2], 0.4, 0.0, 1, 0.0, 0.0, [6.0, 8000.0, 100.0, 150.0, 18000.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, -1.0]),
    pt("sax", "Saxophone ténor", "Tenor saxophone", "wind", 0, [2, 4], 0.4, 0.0, 1, 0.02, 0.0, [6.0, 8000.0, 100.0, 160.0, 18000.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0]),
    pt("vibraphone", "Vibraphone", "Vibraphone", "keys", 1, [5, 0], 0.0, 0.0, 1, 0.1, 0.0, [0.5, 8000.0, 100.0, 700.0, 18000.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, -3.5]),
    pt("guitar_jazz", "Guitare jazz", "Jazz guitar", "guitar", 2, [2, 0], 0.0, 0.0, 1, 0.0, 0.0, [0.5, 8000.0, 100.0, 150.0, 5200.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 4.0]),
    pt("bass_pick", "Basse au médiator", "Picked bass", "bass", 2, [1, 0], 0.0, 0.0, 1, 0.0, 0.0, [0.5, 8000.0, 100.0, 100.0, 5000.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 1.0]),
    pt("sax_alto", "Saxophone alto", "Alto saxophone", "wind", 0, [2, 0], 0.0, 0.0, 1, 0.0, 0.0, [8.0, 8000.0, 100.0, 160.0, 18000.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0]),
    pt("epiano_fm", "Piano FM", "FM piano", "keys", 1, [2, 0], 0.0, 0.0, 1, 0.0, 0.0, [0.5, 8000.0, 100.0, 240.0, 18000.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0]),
    pt("harpsichord", "Clavecin", "Harpsichord", "keys", 2, [2, 0], 0.0, 0.0, 1, 0.0, 0.0, [0.5, 8000.0, 100.0, 120.0, 18000.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, -3.0]),
    pt("kalimba", "Kalimba", "Kalimba", "keys", 1, [5, 0], 0.0, 0.0, 1, 0.0, 0.0, [0.5, 8000.0, 100.0, 500.0, 18000.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, -1.0]),
    pt("glock", "Glockenspiel", "Glockenspiel", "keys", 1, [4, 0], 0.0, 0.0, 1, 0.0, 0.0, [0.5, 8000.0, 100.0, 900.0, 18000.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, -1.0]),
    pt("tubular", "Cloches tubulaires", "Tubular bells", "keys", 1, [4, 0], 0.0, 0.0, 1, 0.0, 0.0, [0.5, 8000.0, 100.0, 1200.0, 18000.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, -3.0]),
    pt("zither", "Cithare", "Zither", "guitar", 2, [2, 0], 0.0, 0.0, 1, 0.0, 0.0, [0.5, 8000.0, 100.0, 400.0, 18000.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 1.0]),
    pt("recorder", "Flûte à bec", "Recorder", "wind", 0, [1, 0], 0.0, 0.0, 1, 0.0, 0.0, [8.0, 8000.0, 100.0, 160.0, 18000.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0]),
    pt("harmonica", "Harmonica", "Harmonica", "wind", 0, [3, 0], 0.0, 0.0, 1, 0.0, 0.0, [8.0, 8000.0, 100.0, 140.0, 18000.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, -1.0])];
/// Banque d'enregistrements d'un son et dosage de pièce par défaut. Sans banque chargée, le synthé ci-dessus prend le relais.
pub fn bank_of(id: &str) -> Option<(&'static str, f32)> { Some(match id { "piano" => ("piano", 14.0), "piano_soft" => ("piano_soft", 16.0), "epiano" => ("epiano", 10.0), "organ" => ("organ", 40.0), "marimba" => ("marimba", 18.0), "vibraphone" => ("vibraphone", 18.0), "bass_pluck" => ("bass_pluck", 0.0), "contrabass" => ("contrabass", 10.0), "strings" => ("strings", 26.0), "strings_stac" => ("strings_stac", 26.0), "pizzicato" => ("pizzicato", 26.0), "violin" => ("violin", 24.0), "cello" => ("cello", 24.0), "harp" => ("harp", 24.0), "guitar" => ("guitar", 14.0), "guitar_steel" => ("guitar_steel", 12.0), "guitar_clean" => ("guitar_clean", 12.0), "guitar_drive" => ("guitar_clean", 10.0), "lead_flute" => ("flute", 24.0), "trumpet" => ("trumpet", 22.0), "sax" => ("sax", 18.0), "brass" => ("brass", 24.0), "guitar_jazz" => ("guitar_jazz", 12.0), "bass_pick" => ("bass_pick", 0.0), "sax_alto" => ("sax_alto", 18.0), "epiano_fm" => ("epiano_fm", 14.0), "harpsichord" => ("harpsichord", 16.0), "kalimba" => ("kalimba", 16.0), "glock" => ("glock", 20.0), "tubular" => ("tubular", 24.0), "zither" => ("zither", 20.0), "recorder" => ("recorder", 22.0), "harmonica" => ("harmonica", 16.0), _ => return None }) }
pub const KIT_BANK: [&str; 12] = ["kit_808", "kit_trap", "kit_club", "kit_boombap", "kit_lofi", "kit_acoustic", "kit_drill", "kit_rnb", "kit_electro", "kit_perc", "kit_rock", "kit_jazz"];
fn defs(i: usize) -> [f32; 13] { let q = &PATCHES[i]; let mut p = [0.0; 13]; p[..12].copy_from_slice(&q.p); p[12] = bank_of(q.id).map_or(0.0, |b| b.1); p }
/// (rapport, amplitude, déclin en s) de chaque partiel.
const PART: [&[(f32, f32, f32)]; 7] = [
    &[(1.0, 1.0, 5.0), (2.0, 0.62, 3.6), (3.0, 0.36, 2.6), (4.0, 0.26, 1.9), (5.0, 0.16, 1.4), (6.0, 0.11, 1.0), (7.0, 0.05, 0.8), (8.0, 0.06, 0.6), (9.0, 0.04, 0.5), (10.0, 0.03, 0.4)],
    &[(1.0, 1.0, 4.0), (2.0, 0.35, 2.2), (3.0, 0.14, 1.3), (4.0, 0.06, 0.8), (5.0, 0.03, 0.5)], &[(1.0, 1.0, 3.5), (2.0, 0.16, 2.0), (3.0, 0.05, 1.0), (14.0, 0.10, 0.18), (1.003, 0.3, 3.0)],
    &[(0.5, 0.7, 1e4), (1.0, 1.0, 1e4), (1.5, 0.5, 1e4), (2.0, 0.6, 1e4), (3.0, 0.3, 1e4), (4.0, 0.35, 1e4), (6.0, 0.12, 1e4), (8.0, 0.15, 1e4)],
    &[(0.5, 0.35, 5.0), (1.0, 1.0, 4.0), (1.19, 0.5, 3.0), (2.0, 0.6, 2.5), (2.74, 0.45, 1.8), (3.76, 0.3, 1.2), (5.4, 0.2, 0.8)], &[(1.0, 1.0, 0.7), (3.93, 0.35, 0.18), (9.2, 0.12, 0.06)],
    &[(1.0, 1.0, 0.9), (2.0, 0.4, 0.6), (4.01, 0.45, 0.45), (7.02, 0.22, 0.3), (11.0, 0.1, 0.2)]];

struct Voice { on: bool, held: bool, sus: bool, note: u8, vel: f32, f: f32, ft: f32, t: f32, amp: f32, st: u8, fe: f32, ph: [f32; 10], svf: [Svf; 2], seed: Rng, ks: Vec<f32>, kw: usize, kl: f32, kf: f32, pr: [[f32; 4]; 10], np: usize, age: u32, pk: f32 }
impl Voice { fn new() -> Self { Voice { on: false, held: false, sus: false, note: 0, vel: 0.0, f: 0.0, ft: 0.0, t: 0.0, amp: 0.0, st: 0, fe: 0.0, ph: [0.0; 10], svf: Default::default(), seed: Rng(12345), ks: vec![], kw: 0, kl: 0.0, kf: 0.0, pr: [[0.0; 4]; 10], np: 0, age: 0, pk: 0.0 } } }
#[inline] fn blep(t: f32, dt: f32) -> f32 { if t < dt { let x = t / dt; x + x - x * x - 1.0 } else if t > 1.0 - dt { let x = (t - 1.0) / dt; x * x + x + x + 1.0 } else { 0.0 } }
#[inline] fn osc(w: u8, p: f32, dt: f32) -> f32 { match w { 0 => (TAU * p).sin(), 1 => 1.0 - 4.0 * (p - 0.5).abs(), 2 => 2.0 * p - 1.0 - blep(p, dt), _ => { let pw = if w == 3 { 0.5 } else { 0.22 }; let q = (p + 1.0 - pw).fract(); (if p < pw { 1.0 } else { -1.0 }) + blep(p, dt) - blep(q, dt) } } }

struct MV { z: usize, pos: f64, note: u8, tune: f32, gl: f32, vel: f32, g: f32, amp: f32, st: u8, t: f32, held: bool, sus: bool, rel: bool, fe: f32, svf: [Svf; 2], age: u32 }
pub struct Synth { pub patch: usize, pub p: [f32; 13], pub bank: Option<Rc<Bank>>, pub zones: Vec<Zone>, mv: Vec<MV>, layered: bool, lastz: Option<usize>, lastn: u8, lastt: f32, now: f32, ped: bool, rng: Rng, room: Option<Box<dyn crate::fx::Fx>>, rb: [Vec<f32>; 2], v: Vec<Voice>, lfo: Lfo, dc: [OnePole; 2], clock: u32, last: f32, pub bend: f32 }
impl Synth {
    pub fn new() -> Self { Self { patch: 0, p: defs(0), bank: None, zones: vec![], mv: Vec::with_capacity(64), layered: false, lastz: None, lastn: 0, lastt: -9.0, now: 0.0, ped: false, rng: Rng(0x5EED), room: None, rb: [vec![0.0; BLOCK], vec![0.0; BLOCK]], v: (0..24).map(|_| Voice::new()).collect(), lfo: Lfo::default(), dc: Default::default(), clock: 0, last: 0.0, bend: 0.0 } }
    pub fn load(&mut self, i: usize) { self.patch = i.min(PATCHES.len() - 1); self.p = defs(self.patch); self.bank = None; self.zones.clear(); self.mv.clear(); }
    pub fn set_bank(&mut self, b: Rc<Bank>, z: Vec<Zone>) { self.layered = z.iter().any(|q| !q.rel && q.v1 < 0.99); self.bank = Some(b); self.zones = z; self.mv.clear(); self.kill(); }
    fn on_real(&mut self, n: u8, vel: f32, sr: f32) {
        self.clock += 1; let same = n == self.lastn && self.now - self.lastt < 2.0; let mono = self.p[9] > 0.5;
        if mono { if let Some(v) = self.mv.iter_mut().filter(|v| v.held && !v.rel).max_by_key(|v| v.age) { v.gl += v.note as f32 - n as f32; v.note = n; v.vel = vel; self.lastn = n; return; } }
        let z = match pick(&self.zones, n, vel, self.clock, self.lastz, same) { Some(z) => z, None => return }; self.lastz = Some(z); self.lastn = n; self.lastt = self.now;
        for v in self.mv.iter_mut() { if v.note == n && v.st < 4 && !v.rel { v.st = 4; v.held = false; v.sus = false; } } // la même corde ne sonne pas deux fois
        while self.mv.len() >= 48 { if let Some(i) = self.mv.iter().enumerate().min_by_key(|(_, v)| (v.held, v.age)).map(|q| q.0) { self.mv.swap_remove(i); } }
        let (dt, dg) = (self.rng.next() * 0.02, self.rng.next() * 0.5); let _ = sr; let de = self.p[7] * 0.005; let two = de > 0.002; // désaccord : deux prises légèrement écartées
        for q in 0..if two { 2 } else { 1 } { let s = if q == 0 { 1.0 } else { -1.0 }; self.mv.push(MV { z, pos: self.zones[z].a, note: n, tune: dt + de * s, gl: 0.0, vel, g: (0.1 + 0.9 * vel.powf(1.5)) * db(dg) * self.zones[z].g * if two { 0.7 } else { 1.0 }, amp: 0.0, st: 1, t: 0.0, held: true, sus: false, rel: false, fe: 1.0, svf: Default::default(), age: self.clock }); }
    }
    fn release(&mut self, i: usize) { let (n, vel, t, amp) = { let v = &mut self.mv[i]; v.st = 4; v.held = false; v.sus = false; (v.note, v.vel, v.t, v.amp) }; if amp < 0.02 || self.mv.len() >= 60 { return; }
        if let Some(z) = self.zones.iter().position(|q| q.rel && n >= q.lo && n <= q.hi) { let age = self.clock; self.mv.push(MV { z, pos: self.zones[z].a, note: n, tune: 0.0, gl: 0.0, vel, g: 0.55 * (0.25 + 0.75 * vel) * (-t * 0.35).exp(), amp: 1.0, st: 2, t: 0.0, held: false, sus: false, rel: true, fe: 1.0, svf: Default::default(), age }); } }
    /// Pédale de sustain : tant qu'elle est enfoncée, les notes relâchées continuent.
    pub fn pedal(&mut self, on: bool) { self.ped = on; if !on { for v in self.v.iter_mut() { if v.sus { v.sus = false; v.held = false; v.st = 4; } } for i in 0..self.mv.len() { if self.mv[i].sus { self.release(i); } } } }
    fn run_real(&mut self, l: &mut [f32], r: &mut [f32], sr: f32) {
        let b = match &self.bank { Some(b) => b.clone(), None => return }; let p = self.p; let ca = 1.0 - coef(p[0] * 0.35, sr); let cd = coef(p[1] * 0.35, sr); let cr = coef(p[3] * 0.3, sr); let cfe = coef(p[1] * 0.3, sr); let gl = coef(p[9] * 0.3, sr); let sus = p[2] * 0.01; let g = db(p[11]) * 1.25; let dg = db(p[8] * 0.45); let dm = 1.0 / (1.0 + p[8] * 0.045); let k = (b.sr / sr) as f64; let ph0 = self.lfo.ph; let lay = self.layered;
        for v in self.mv.iter_mut() { let z = self.zones[v.z]; let mut lf = Lfo { ph: ph0 }; let loops = z.le > z.ls && z.le > 0.0; let ll = z.le - z.ls; let xf = (0.25 * b.sr as f64).min(ll * 0.45); let mut st = 0.0f64; let mut flt = false;
            for i in 0..l.len() {
                let vb = sin1(lf.step(5.4, sr)) * p[10] * 0.003 * (v.t * 2.0).min(1.0); v.gl *= gl; v.t += 1.0 / sr;
                if i % 16 == 0 { st = k * exp2f((v.note as f32 + v.gl + v.tune + vb + self.bend - z.root) / 12.0) as f64; let base = if lay || v.rel { 20000.0 } else { 1700.0 * exp2f(v.vel * 3.9) }; let fc = base.min(p[4] * exp2f(p[6] * 0.05 * v.fe * (0.4 + 0.6 * v.vel))); flt = fc < 17000.0 || p[5] > 1.0; if flt { for q in v.svf.iter_mut() { q.set(fc, 0.7 + p[5] * 0.08, sr); } } }
                match v.st { 1 => { v.amp += ca * (1.05 - v.amp); if v.amp >= 1.0 { v.amp = 1.0; v.st = 2; } } 2 => { if !v.rel { v.amp = sus + cd * (v.amp - sus); } } _ => { v.amp *= cr; } } v.fe *= cfe;
                if v.amp < 2e-4 && v.st != 1 || v.pos >= z.b { v.st = 9; break; }
                let mut o = [b.read(v.pos, 0), b.read(v.pos, 1)];
                if loops && v.pos > z.le - xf { let x = ((v.pos - (z.le - xf)) / xf) as f32; let q = v.pos - ll; let (a, c) = ((x * 0.25 + 0.25), x * 0.25); let (ga, gc) = (sin1(a), sin1(c)); for c in 0..2 { o[c] = o[c] * ga + b.read(q, c) * gc; } }
                v.pos += st; if loops && v.pos >= z.le { v.pos -= ll; }
                let a = v.amp * v.g * g; for c in 0..2 { let mut y = o[c]; if flt { y = v.svf[c].run(y).0; } if p[8] > 0.1 { y = (y * dg * (0.4 + 0.6 * v.vel)).tanh() * dm * 0.9; } if c == 0 { l[i] += y * a; } else { r[i] += y * a; } }
            } }
        self.mv.retain(|v| v.st != 9); self.lfo.ph = (ph0 + 5.4 / sr * l.len() as f32).fract();
    }
    pub fn on(&mut self, n: u8, vel: f32, sr: f32) {
        if !self.zones.is_empty() { self.on_real(n, vel, sr); return; }
        let pa = PATCHES[self.patch]; self.clock += 1; let f = 440.0 * ((n as f32 - 69.0) / 12.0).exp2();
        let mono = self.p[9] > 0.5; if mono { // legato : la note tenue glisse vers la nouvelle sans repartir de zéro (slides de 808)
            if let Some(v) = self.v.iter_mut().filter(|v| v.on && v.held).max_by_key(|v| v.age) { v.note = n; v.ft = f; v.vel = vel; v.sus = false; self.last = f; return; } for v in self.v.iter_mut() { if v.on { v.st = 4; } } }
        let i = self.v.iter().position(|v| !v.on).unwrap_or_else(|| { let mut b = 0; for i in 0..self.v.len() { let (x, y) = (&self.v[i], &self.v[b]); if (x.held, x.age) < (y.held, y.age) { b = i; } } b });
        let v = &mut self.v[i]; let from = f; self.last = f;
        v.on = true; v.sus = false; v.held = true; v.note = n; v.vel = vel; v.ft = f; v.f = from; v.t = 0.0; v.amp = 0.0; v.st = 1; v.fe = 1.0; v.age = self.clock; v.seed = Rng(n as u32 * 7919 + self.clock * 104729 + 1); v.svf = Default::default(); v.pk = 1.0;
        for k in 0..10 { v.ph[k] = if pa.eng == 0 && pa.uni > 1 { v.seed.next() * 0.5 + 0.5 } else { 0.0 }; }
        if pa.eng == 1 { let t = PART[pa.w[0] as usize]; v.np = t.len(); let br = 0.35 + 0.65 * vel; let hi = (n as f32 - 60.0) / 12.0;
            for (k, (r, a, d)) in t.iter().enumerate() { let ih = if pa.w[0] < 2 { (1.0 + 0.0004 * r * r).sqrt() } else { 1.0 }; let fk = f * r * ih; let w = TAU * fk / sr; let dc = (-1.0 / (d * (-hi * 0.45).exp2() * sr * 0.45)).exp(); let am = if fk > sr * 0.45 { 0.0 } else { a * br.powf(k as f32 * 0.5) * if pa.w[0] < 2 { (-(hi.max(0.0)) * 0.25 * k as f32).exp() } else { 1.0 } }; v.pr[k] = [am * 0.0, am, w, dc]; } }
        if pa.eng == 2 { let l = sr / f; let n = l as usize + 4; v.ks.clear(); v.ks.resize(n.max(8), 0.0); let (bri, pos) = [(0.35, 0.28), (0.18, 0.2), (0.7, 0.14)][pa.w[0] as usize]; let mut z = 0.0; let m = l as usize; let mut tmp = vec![0.0; m + 1];
            for x in tmp.iter_mut() { z += (bri * (0.5 + 0.5 * vel)) * (v.seed.next() - z); *x = z; } let k = (m as f32 * pos) as usize; for i in 0..m { v.ks[i] = (tmp[i] - tmp[(i + m - k) % m]) * 1.1; } let mean = v.ks[..m].iter().sum::<f32>() / m.max(1) as f32; for i in 0..m { v.ks[i] -= mean; } v.kw = m % v.ks.len(); v.kl = l; v.kf = 0.0; }
    }
    pub fn off(&mut self, n: u8) { let ped = self.ped; for v in self.v.iter_mut() { if v.on && v.held && v.note == n { if ped { v.sus = true; } else { v.held = false; v.st = 4; } } } for i in 0..self.mv.len() { if self.mv[i].held && self.mv[i].note == n { if ped { self.mv[i].sus = true; self.mv[i].held = false; } else { self.release(i); } } } }
    pub fn all_off(&mut self) { for v in self.v.iter_mut() { if v.held { v.held = false; v.sus = false; v.st = 4; } } for i in 0..self.mv.len() { if self.mv[i].held || self.mv[i].sus { self.release(i); } } }
    pub fn kill(&mut self) { for v in self.v.iter_mut() { v.on = false; v.held = false; v.sus = false; } self.mv.clear(); self.room = None; }
    pub fn run(&mut self, l: &mut [f32], r: &mut [f32], sr: f32) {
        self.now += l.len() as f32 / sr; let n = l.len(); if self.p[12] < 0.5 { self.dry(l, r, sr); return; }
        // Pièce : le son sec part aussi dans une petite réverbe commune à toutes les notes.
        let (mut a, mut b) = (std::mem::take(&mut self.rb[0]), std::mem::take(&mut self.rb[1])); a[..n].fill(0.0); b[..n].fill(0.0); self.dry(&mut a[..n], &mut b[..n], sr); for i in 0..n { l[i] += a[i]; r[i] += b[i]; }
        let w = self.p[12] * 0.0075; let fx = self.room.get_or_insert_with(|| { let mut f = crate::fx::mk("rev_room", sr); for (i, v) in [10.0, 0.95, 48.0, 42.0, 160.0, 9000.0, 100.0, 0.0].iter().enumerate() { f.set(i, *v); } f });
        fx.run(&mut a[..n], &mut b[..n], &crate::fx::Ctx { sr, bpm: 120.0, beat: 0.0, playing: false, sc: None }); for i in 0..n { l[i] += a[i] * w; r[i] += b[i] * w; } self.rb = [a, b];
    }
    fn dry(&mut self, l: &mut [f32], r: &mut [f32], sr: f32) {
        if !self.zones.is_empty() { self.run_real(l, r, sr); return; }
        let pa = PATCHES[self.patch]; let p = self.p; let ca = 1.0 - coef(p[0] * 0.35, sr); let cd = coef(p[1] * 0.35, sr); let cr = coef(p[3] * 0.3, sr); let cfe = coef(p[1] * 0.3, sr); let gl = if p[9] > 0.5 { coef(p[9] * 0.3, sr) } else { 0.0 };
        let sus = p[2] * 0.01; let g = db(p[11]) * 0.22; let dg = db(p[8] * 0.3); let dm = 1.0 / (1.0 + p[8] * 0.03); let vibd = p[10] * 0.0002; let bend = (self.bend / 12.0).exp2(); let ph0 = self.lfo.ph;
        for v in self.v.iter_mut() { if !v.on { continue; } let mut lf = Lfo { ph: ph0 }; let uni = pa.uni.max(1); let ug = 1.0 / (uni as f32).sqrt(); let mut dt = [0f32; 10];
            for i in 0..l.len() {
                let vb = 1.0 + vibd * sin1(lf.step(5.3, sr)) * (v.t * 3.0).min(1.0); v.f = v.ft + gl * (v.f - v.ft); v.t += 1.0 / sr;
                match v.st { 1 => { v.amp += ca * (1.05 - v.amp); if v.amp >= 1.0 { v.amp = 1.0; v.st = 2; } } 2 => { v.amp = sus + cd * (v.amp - sus); } _ => { v.amp *= cr; } }
                if v.amp < 1e-4 && v.st != 1 { v.on = false; break; } v.fe *= cfe;
                let mut o = [0f32; 2];
                match pa.eng {
                    0 => { if i % 16 == 0 { let pe = if pa.penv > 0.0 { (pa.penv / 12.0 * (-v.t * 38.0).exp()).exp2() } else { 1.0 }; let f = v.f * vb * pe * bend; for u in 0..uni { let d = if uni > 1 { (u as f32 / (uni - 1) as f32 - 0.5) * 2.0 } else { 0.0 }; dt[u] = (f * (d * p[7] / 1200.0).exp2() / sr).min(0.45); dt[5 + u] = (f * ((pa.semi * 100.0 - d * p[7] * 0.7 + p[7] * 0.3) / 1200.0).exp2() / sr).min(0.45); }
                            let fc = (p[4] * (p[6] * 0.05 * v.fe * (0.4 + 0.6 * v.vel)).exp2() * ((v.note as f32 - 60.0) / 36.0).exp2()).min(sr * 0.44); for q in v.svf.iter_mut() { q.set(fc, 0.6 + p[5] * 0.08, sr); } }
                        for u in 0..uni { v.ph[u] += dt[u]; if v.ph[u] >= 1.0 { v.ph[u] -= 1.0; } let a = osc(pa.w[0], v.ph[u], dt[u]) * (1.0 - pa.mix); let mut b = 0.0; if pa.mix > 0.0 { v.ph[5 + u] += dt[5 + u]; if v.ph[5 + u] >= 1.0 { v.ph[5 + u] -= 1.0; } b = osc(pa.w[1], v.ph[5 + u], dt[5 + u]) * pa.mix; } let pan = if uni > 1 { (u as f32 / (uni - 1) as f32 - 0.5) * 0.9 * if u % 2 == 0 { 1.0 } else { -1.0 } } else { 0.0 }; let y = (a + b) * ug; o[0] += y * (1.0 - pan); o[1] += y * (1.0 + pan); }
                        if pa.noise > 0.0 { let n = v.seed.next() * pa.noise * 3.0; o[0] += n; o[1] += n; } o[0] = v.svf[0].run(o[0]).0; o[1] = v.svf[1].run(o[1]).0; }
                    1 => { let mut y = 0.0; if i % 16 == 0 { for k in 0..v.np { let w = v.pr[k][2] * vb * bend; let (s, c) = w.sin_cos(); dt[k] = s; v.ph[k] = c; } } for k in 0..v.np { let q = &mut v.pr[k]; let (c, s, d) = (v.ph[k], dt[k], q[3]); let re = q[1] * c - q[0] * s; let im = q[1] * s + q[0] * c; q[1] = re * d; q[0] = im * d; y += q[0]; }
                        if pa.noise > 0.0 && v.t < 0.03 { y += v.seed.next() * pa.noise * (-v.t * 220.0).exp() * v.vel; } if i % 16 == 0 { let fc = (p[4] * (0.35 + 0.65 * v.vel) * ((v.note as f32 - 60.0) / 30.0).exp2()).min(sr * 0.44); v.svf[0].set(fc, 0.7, sr); } let y = v.svf[0].run(y).0; let pn = ((v.note as f32 - 60.0) / 48.0).clamp(-0.5, 0.5); o = [y * (1.0 - pn), y * (1.0 + pn)]; }
                    _ => { let n = v.ks.len(); let len = (v.kl / (vb * bend)).clamp(4.0, n as f32 - 2.0) - 0.5; let mut rp = v.kw as f32 - len; if rp < 0.0 { rp += n as f32; } let k = rp as usize; let fr = rp - k as f32; let y = v.ks[k % n] * (1.0 - fr) + v.ks[(k + 1) % n] * fr; let damp = [0.42, 0.5, 0.3][pa.w[0] as usize]; let lp = y * (1.0 - damp) + v.kf * damp; v.kf = y; let dec = (10f32).powf(-3.0 * v.kl / (sr * [3.2, 5.0, 5.5][pa.w[0] as usize] * (-(v.note as f32 - 52.0) / 30.0).exp2())); v.ks[v.kw] = flush(lp * dec); v.kw = (v.kw + 1) % n; if i % 16 == 0 { v.svf[0].set(p[4], 0.7, sr); } let q = v.svf[0].run(y).0 * 2.2; o = [q, q]; } }
                let a = v.amp * (0.25 + 0.75 * v.vel) * g; for c in 0..2 { let mut y = o[c]; if p[8] > 0.1 { y = (y * dg).tanh() * dm * 1.6; } if c == 0 { l[i] += y * a; } else { r[i] += y * a; } }
            } }
        self.lfo.ph = (ph0 + 5.3 / sr * l.len() as f32).fract(); let _ = &self.dc;
    }
}

pub const PADS: [(&str, &str); 12] = [("Kick", "Kick"), ("Rim", "Rim"), ("Snare", "Snare"), ("Clap", "Clap"), ("Tom grave", "Low tom"), ("Tom médium", "Mid tom"), ("Tom aigu", "High tom"), ("Charley fermé", "Closed hat"), ("Charley ouvert", "Open hat"), ("Crash", "Crash"), ("Ride", "Ride"), ("Shaker", "Shaker")];
pub const KITS: [(&str, &str, &str); 12] = [("808", "Kit 808", "808 kit"), ("trap", "Trap", "Trap"), ("club", "Club", "Club"), ("boombap", "Boom bap", "Boom bap"), ("lofi", "Lo-fi", "Lo-fi"), ("acoustic", "Acoustique", "Acoustic"), ("drill", "Drill", "Drill"), ("rnb", "R&B", "R&B"), ("electro", "Électro", "Electro"), ("perc", "Percussions", "Percussion"), ("rock", "Rock", "Rock"), ("jazz", "Jazz aux balais", "Jazz brushes")];
/// Synthétise un son de batterie. Note MIDI = 36 + pad.
pub fn drum(kit: usize, pad: usize, sr: f32) -> Vec<f32> {
    let k = kit.min(5); let mut rng = Rng(1 + (kit * 31 + pad * 7 + 3) as u32 * 2654435); let n = |s: f32| (s * sr) as usize; let e = |t: f32, d: f32| (-t / d).exp();
    let mut o: Vec<f32> = match pad {
        0 => { let (f0, f1, pd, d, ck, dr) = [(120.0, 45.0, 0.03, 0.42, 0.15, 1.3), (190.0, 48.0, 0.022, 0.28, 0.5, 2.6), (230.0, 50.0, 0.02, 0.16, 0.8, 2.2), (150.0, 58.0, 0.018, 0.13, 0.6, 2.4), (130.0, 55.0, 0.02, 0.14, 0.25, 2.0), (135.0, 62.0, 0.012, 0.12, 0.7, 1.5)][k]; let mut ph = 0.0; let mut z = 0.0;
            (0..n(d * 6.0)).map(|i| { let t = i as f32 / sr; ph += (f1 + (f0 - f1) * e(t, pd)) / sr; z += 0.4 * (rng.next() - z); ((TAU * ph).sin() * e(t, d) * dr + z * ck * e(t, 0.004)).tanh() * 0.95 }).collect() }
        1 => { let f = [1700.0, 1900.0, 2100.0, 1500.0, 1300.0, 1650.0][k]; (0..n(0.12)).map(|i| { let t = i as f32 / sr; ((TAU * f * t).sin() * 0.6 + (TAU * f * 0.47 * t).sin() * 0.5 + rng.next() * 0.35 * e(t, 0.004)) * e(t, 0.016) }).collect() }
        2 => { let (f, td, nd, na, hp) = [(185.0, 0.09, 0.11, 0.6, 1400.0), (205.0, 0.06, 0.13, 0.9, 1900.0), (210.0, 0.05, 0.12, 0.8, 1500.0), (190.0, 0.07, 0.12, 0.9, 900.0), (175.0, 0.06, 0.09, 0.7, 700.0), (195.0, 0.08, 0.16, 0.8, 1000.0)][k]; let mut h = Biquad::new(Bq::Hp, hp, 0.7, 0.0, sr); let mut lp = Biquad::new(Bq::Lp, 11000.0, 0.7, 0.0, sr);
            (0..n(0.7)).map(|i| { let t = i as f32 / sr; let f2 = f * (1.0 + 0.6 * e(t, 0.008)); let b = ((TAU * f2 * t).sin() + 0.5 * (TAU * f2 * 1.78 * t).sin()) * e(t, td) * 0.65; let w = lp.run(h.run(rng.next(), 0), 0) * na * (e(t, nd) + 0.6 * e(t, 0.006)); ((b + w) * 1.4).tanh() * 0.9 }).collect() }
        3 => { let mut bp = Biquad::new(Bq::Bp, [1150.0, 1300.0, 1250.0, 1000.0, 900.0, 1200.0][k], 1.1, 0.0, sr); let mut hp = Biquad::new(Bq::Hp, 650.0, 0.7, 0.0, sr); let d = [0.11, 0.09, 0.08, 0.1, 0.07, 0.09][k];
            (0..n(0.6)).map(|i| { let t = i as f32 / sr; let mut g = 0.0; for q in [0.0, 0.0105, 0.021] { if t >= q { g += e(t - q, 0.0035); } } if t >= 0.03 { g += 0.8 * e(t - 0.03, d); } (hp.run(bp.run(rng.next(), 0), 0) * g * 2.4).tanh() }).collect() }
        4..=6 => { let f = [80.0, 120.0, 170.0][pad - 4] * [1.0, 1.1, 1.0, 1.05, 0.95, 1.2][k]; let d = [0.32, 0.22, 0.18, 0.2, 0.18, 0.24][k]; let mut ph = 0.0; (0..n(d * 5.0)).map(|i| { let t = i as f32 / sr; ph += f * (1.0 + 0.7 * e(t, 0.03)) / sr; ((TAU * ph).sin() * e(t, d) * 1.3 + rng.next() * 0.12 * e(t, 0.012)).tanh() * 0.85 }).collect() }
        7..=10 => { let d = match pad { 7 => [0.035, 0.028, 0.032, 0.035, 0.03, 0.04][k], 8 => [0.28, 0.24, 0.2, 0.22, 0.18, 0.32][k], 9 => 0.75, _ => 0.6 }; let b = [1.0, 1.15, 1.1, 0.9, 0.75, 1.05][k]; let rf = [205.3, 304.4, 369.6, 522.7, 540.0, 800.0]; let mut hp = Biquad::new(Bq::Hp, if pad >= 9 { 3500.0 } else { 7200.0 } * b, 0.8, 0.0, sr); let mut bp = Biquad::new(Bq::Peak, 9500.0 * b, 0.8, 5.0, sr); let nz = if k == 5 || pad == 9 { 0.8 } else { 0.35 }; let mt = if pad == 10 { 0.8 } else { 0.5 }; let mut ph = [0f32; 6];
            (0..n(d * 5.5)).map(|i| { let t = i as f32 / sr; let mut m = 0.0; for q in 0..6 { ph[q] = (ph[q] + rf[q] * 1.6 * b / sr).fract(); m += if ph[q] < 0.5 { 1.0 } else { -1.0 }; } let x = m / 6.0 * mt * 2.0 + rng.next() * nz; bp.run(hp.run(x, 0), 0) * (e(t, d) + if pad >= 9 { 0.5 * e(t, 0.01) } else { 0.0 }) * if pad == 10 { 0.4 } else { 0.55 } }).collect() }
        _ => { let mut hp = Biquad::new(Bq::Bp, 6800.0, 0.9, 0.0, sr); (0..n(0.16)).map(|i| { let t = i as f32 / sr; hp.run(rng.next(), 0) * (t / 0.018).min(1.0) * e((t - 0.018).max(0.0), 0.028) * 1.1 }).collect() } };
    if k == 4 { let mut lp = Biquad::new(Bq::Lp, 5200.0, 0.7, 0.0, sr); for x in o.iter_mut() { *x = (lp.run(*x, 0) * 24.0).round() / 24.0; } }
    let m = o.len(); let f = (0.004 * sr) as usize; for i in 0..f.min(m) { o[m - 1 - i] *= i as f32 / f as f32; }
    let pk = o.iter().fold(0f32, |a, b| a.max(b.abs())).max(1e-6); let tg = [0.95, 0.6, 0.85, 0.75, 0.8, 0.8, 0.8, 0.42, 0.42, 0.5, 0.38, 0.35][pad.min(11)]; for x in o.iter_mut() { *x *= tg / pk; } o
}
struct Hit { pad: usize, pos: f64, vel: f32, fade: f32, z: Option<usize>, hold: bool, s: Option<Rc<Sample>> }
pub struct Drums { pub bank: Option<Rc<Bank>>, pub zones: Vec<Zone>, seq: u32, pub kit: usize, buf: Vec<Option<Vec<f32>>>, hits: Vec<Hit>, pub pp: [[f32; 4]; 12], pub own: [Option<Rc<Sample>>; 12] }
impl Drums {
    pub fn new() -> Self { Self { bank: None, zones: vec![], seq: 0, kit: 0, buf: (0..12).map(|_| None).collect(), hits: Vec::with_capacity(64), pp: [[0.0, 0.0, 0.0, 100.0]; 12], own: Default::default() } }
    pub fn load(&mut self, k: usize) { self.kit = k; self.bank = None; self.zones.clear(); for b in self.buf.iter_mut() { *b = None; } self.hits.clear(); }
    pub fn warm(&mut self, sr: f32) -> bool { if let Some(i) = self.buf.iter().position(|b| b.is_none()) { self.buf[i] = Some(drum(self.kit, i, sr)); true } else { false } }
    /// Une force supérieure à 1,5 (force + 2) marque une note dont la longueur compte : `off` coupera le son.
    pub fn on(&mut self, n: u8, vel: f32, sr: f32) { let hold = vel > 1.5; let vel = if hold { vel - 2.0 } else { vel }; let p = (n as i32 - 36).rem_euclid(12) as usize; self.seq += 1; let own = self.own[p].clone(); let z = if own.is_some() { None } else { pick(&self.zones, 36 + p as u8, vel, self.seq, None, false) }; if own.is_none() && z.is_none() && self.buf[p].is_none() { self.buf[p] = Some(drum(self.kit, p, sr)); } for h in self.hits.iter_mut() { if h.pad == p || (h.pad == 8 && p == 7) { h.fade = h.fade.min(0.999); } } if self.hits.len() < 60 { self.hits.push(Hit { pad: p, pos: z.map_or(0.0, |z| self.zones[z].a), vel, fade: 1.0, z, hold, s: own }); } }
    pub fn off(&mut self, n: u8) { let p = (n as i32 - 36).rem_euclid(12) as usize; if let Some(h) = self.hits.iter_mut().rev().find(|h| h.pad == p) { if h.hold { h.hold = false; h.fade = h.fade.min(0.999); } } }
    pub fn kill(&mut self) { self.hits.clear(); }
    /// pp : volume dB, pan, accordage (demi-tons), tenue %.
    pub fn run(&mut self, l: &mut [f32], r: &mut [f32], sr: f32) { let rel = coef(6.0, sr);
        for h in self.hits.iter_mut() { if let Some(s) = &h.s { let q = self.pp[h.pad]; let st = (q[2] / 12.0).exp2() as f64 * (s.sr / sr) as f64; let g = db(q[0]) * (0.08 + 0.92 * h.vel.powf(1.5)) * 0.8; let (gl, gr) = (g * (1.0 - (q[1] * 0.01).max(0.0)), g * (1.0 + (q[1] * 0.01).min(0.0))); let len = s.len() as f64; let end = len * (q[3] * 0.01).clamp(0.05, 1.0) as f64;
                for i in 0..l.len() { if h.pos >= end { h.fade *= rel; } if h.pos + 1.0 >= len || h.fade < 1e-3 { h.fade = 0.0; break; } if h.fade < 1.0 { h.fade *= rel; } l[i] += s.read(0, h.pos) * h.fade * gl; r[i] += s.read(1, h.pos) * h.fade * gr; h.pos += st; } continue; }
            if let (Some(z), Some(bk)) = (h.z, &self.bank) { let z = self.zones[z]; let q = self.pp[h.pad]; let st = ((q[2] + 60.0 - z.root) / 12.0).exp2() as f64 * (bk.sr / sr) as f64; let g = z.g * db(q[0]) * (0.08 + 0.92 * h.vel.powf(1.5)) * [1.0, 0.55, 0.95, 0.8, 0.9, 0.85, 0.85, 0.36, 0.42, 0.6, 0.4, 0.34][h.pad]; let (gl, gr) = (g * (1.0 - (q[1] * 0.01).max(0.0)), g * (1.0 + (q[1] * 0.01).min(0.0))); let end = z.a + (z.b - z.a) * (q[3] * 0.01).clamp(0.05, 1.0) as f64;
                for i in 0..l.len() { if h.pos >= end { h.fade *= rel; } if h.pos >= z.b || h.fade < 1e-3 { h.fade = 0.0; break; } if h.fade < 1.0 { h.fade *= rel; } l[i] += bk.read(h.pos, 0) * h.fade * gl; r[i] += bk.read(h.pos, 1) * h.fade * gr; h.pos += st; } continue; }
            let b = match &self.buf[h.pad] { Some(b) => b, None => continue }; let q = self.pp[h.pad]; let st = (q[2] / 12.0).exp2() as f64; let g = db(q[0]) * h.vel.powf(1.4) * 0.8; let (gl, gr) = (g * (1.0 - (q[1] * 0.01).max(0.0)), g * (1.0 + (q[1] * 0.01).min(0.0))); let end = b.len() as f64 * (q[3] * 0.01).clamp(0.05, 1.0) as f64; for i in 0..l.len() { let k = h.pos as usize; if h.pos >= end { h.fade *= rel; } if k + 1 >= b.len() || h.fade < 1e-3 { h.fade = 0.0; break; } if h.fade < 1.0 { h.fade *= rel; } let f = (h.pos - k as f64) as f32; let y = (b[k] * (1.0 - f) + b[k + 1] * f) * h.fade; l[i] += y * gl; r[i] += y * gr; h.pos += st; } }
        self.hits.retain(|h| h.fade > 0.0); }
}
struct SV { on: bool, held: bool, note: u8, pos: f64, end: f64, st: f64, vel: f32, amp: f32 }
/// p : mode (0 tranches, 1 mélodique), note racine, attaque ms, relâchement ms, volume dB, boucle.
pub struct Sampler { pub smp: Option<Rc<Sample>>, pub sl: Vec<(f64, f64)>, pub p: [f32; 6], v: Vec<SV> }
impl Sampler {
    pub fn new() -> Self { Self { smp: None, sl: vec![], p: [0.0, 60.0, 1.0, 40.0, 0.0, 0.0], v: vec![] } }
    pub fn on(&mut self, n: u8, vel: f32, sr: f32) { let s = match &self.smp { Some(s) => s, None => return }; let k = (s.sr / sr) as f64; let (a, b, st) = if self.p[0] < 0.5 { let i = n as i32 - 36; if i < 0 || i as usize >= self.sl.len().max(1) { return; } let (a, b) = self.sl.get(i as usize).copied().unwrap_or((0.0, 1e9)); (a * s.sr as f64, (b * s.sr as f64).min(s.len() as f64), k) } else { (0.0, s.len() as f64, k * ((n as f64 - self.p[1] as f64) / 12.0).exp2()) }; if self.v.len() > 30 { self.v.remove(0); } self.v.push(SV { on: true, held: true, note: n, pos: a, end: b, st, vel, amp: 0.0 }); }
    pub fn off(&mut self, n: u8) { for v in self.v.iter_mut() { if v.note == n { v.held = false; } } }
    pub fn all_off(&mut self) { for v in self.v.iter_mut() { v.held = false; } }
    pub fn kill(&mut self) { self.v.clear(); }
    pub fn run(&mut self, l: &mut [f32], r: &mut [f32], sr: f32) { let s = match &self.smp { Some(s) => s.clone(), None => return }; let at = 1.0 / (self.p[2].max(0.5) * 0.001 * sr); let rl = 1.0 / (self.p[3].max(2.0) * 0.001 * sr); let g = db(self.p[4]);
        for v in self.v.iter_mut() { for i in 0..l.len() { if v.held { v.amp = (v.amp + at).min(1.0); } else { v.amp -= rl; } if v.pos >= v.end { if self.p[5] > 0.5 && self.p[0] > 0.5 { v.pos -= v.end; } else { v.on = false; } } if v.amp <= 0.0 && !v.held { v.on = false; } if !v.on { break; } let ef = (((v.end - v.pos) / v.st) as f32 / 96.0).min(1.0); let a = v.amp * v.vel * g * ef; l[i] += s.read(0, v.pos) * a; r[i] += s.read(1, v.pos) * a; v.pos += v.st; } } self.v.retain(|v| v.on); }
}
pub enum Inst { None, Synth(Synth), Drums(Drums), Sampler(Sampler) }
impl Inst {
    pub fn on(&mut self, n: u8, v: f32, sr: f32) { match self { Inst::Synth(s) => s.on(n, v, sr), Inst::Drums(s) => s.on(n, v, sr), Inst::Sampler(s) => s.on(n, v, sr), _ => {} } }
    pub fn off(&mut self, n: u8) { match self { Inst::Synth(s) => s.off(n), Inst::Drums(s) => s.off(n), Inst::Sampler(s) => s.off(n), _ => {} } }
    pub fn all_off(&mut self) { match self { Inst::Synth(s) => s.all_off(), Inst::Sampler(s) => s.all_off(), _ => {} } }
    pub fn kill(&mut self) { match self { Inst::Synth(s) => s.kill(), Inst::Drums(s) => s.kill(), Inst::Sampler(s) => s.kill(), _ => {} } }
    pub fn run(&mut self, l: &mut [f32], r: &mut [f32], sr: f32) { match self { Inst::Synth(s) => s.run(l, r, sr), Inst::Drums(s) => s.run(l, r, sr), Inst::Sampler(s) => s.run(l, r, sr), _ => {} } }
}
pub fn inst_json() -> String {
    let mut o = String::from("{\"patches\":["); for (i, p) in PATCHES.iter().enumerate() { if i > 0 { o.push(','); } o += &format!("{{\"id\":\"{}\",\"fr\":\"{}\",\"en\":\"{}\",\"cat\":\"{}\",\"bank\":\"{}\",\"p\":{:?}}}", p.id, p.fr, p.en, p.cat, bank_of(p.id).map_or("", |b| b.0), defs(i)); }
    o += "],\"params\":["; for (i, q) in SP.iter().enumerate() { if i > 0 { o.push(','); } o += &format!("{{\"k\":\"{}\",\"fr\":\"{}\",\"en\":\"{}\",\"min\":{},\"max\":{},\"def\":0,\"unit\":\"{}\",\"t\":{}}}", q.0, q.1, q.2, q.3, q.4, q.5, q.6); }
    o += "],\"kits\":["; for (i, q) in KITS.iter().enumerate() { if i > 0 { o.push(','); } o += &format!("{{\"id\":\"{}\",\"fr\":\"{}\",\"en\":\"{}\",\"bank\":\"{}\"}}", q.0, q.1, q.2, KIT_BANK[i]); }
    o += "],\"pads\":["; for (i, q) in PADS.iter().enumerate() { if i > 0 { o.push(','); } o += &format!("{{\"fr\":\"{}\",\"en\":\"{}\"}}", q.0, q.1); } o += "]}"; let _ = PI; o
}

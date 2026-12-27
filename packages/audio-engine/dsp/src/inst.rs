//! Instruments : lecteur d'échantillons multicouche, batterie échantillonnée, sampler. Tout vient de banques libres ; seul le synthé réglable (lab.rs) calcule son timbre, à partir d'ondes libres.
use crate::dsp::*;
use std::f32::consts::PI;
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
#[derive(Clone, Copy, Default)] pub struct Zone { pub a: f64, pub b: f64, pub root: f32, pub lo: u8, pub hi: u8, pub v0: f32, pub v1: f32, pub rr: u8, pub ls: f64, pub le: f64, pub rel: bool, pub g: f32, pub lc: f32 }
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
pub struct Patch { pub id: &'static str, pub fr: &'static str, pub en: &'static str, pub cat: &'static str, pub bank: &'static str, pub room: f32, pub p: [f32; 12] }
const fn pt(id: &'static str, fr: &'static str, en: &'static str, cat: &'static str, bank: &'static str, room: f32, p: [f32; 12]) -> Patch { Patch { id, fr, en, cat, bank, room, p } }
/// Chaque son joue une banque d'échantillons (tools/build_*.py, LICENSES.md). Le moteur ne fabrique aucun timbre lui-même, sauf celui du synthé réglable. L'ordre est celui des projets enregistrés : on ajoute à la fin.
pub const PATCHES: [Patch; 63] = [
    pt("piano", "Piano à queue", "Grand piano", "keys", "piano", 14.0, [0.5, 8000.0, 100.0, 240.0, 18000.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, -5.0]),
    pt("piano_soft", "Piano feutré", "Felt piano", "keys", "piano_soft", 16.0, [0.5, 8000.0, 100.0, 300.0, 3400.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, -5.0]),
    pt("epiano", "Piano électrique", "Electric piano", "keys", "epiano", 10.0, [0.5, 8000.0, 100.0, 220.0, 18000.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0]),
    pt("organ", "Orgue d'église", "Pipe organ", "keys", "organ", 40.0, [8.0, 8000.0, 100.0, 160.0, 18000.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, -4.0]),
    pt("bell", "Carillon à main", "Hand chimes", "keys", "bell", 24.0, [0.5, 8000.0, 100.0, 900.0, 18000.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, -2.0]),
    pt("marimba", "Marimba", "Marimba", "keys", "marimba", 18.0, [0.5, 8000.0, 100.0, 700.0, 18000.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, -1.0]),
    pt("bass808", "Basse 808", "808 bass", "bass", "bass808", 0.0, [0.5, 3000.0, 0.0, 120.0, 18000.0, 0.0, 0.0, 0.0, 28.0, 45.0, 0.0, 0.5]),
    pt("bass_sub", "Sub", "Sub", "bass", "bass_sub", 0.0, [4.0, 1000.0, 100.0, 80.0, 18000.0, 0.0, 0.0, 0.0, 5.0, 20.0, 0.0, 4.0]),
    pt("bass_analog", "Basse analogique", "Analog bass", "bass", "bass_analog", 0.0, [1.0, 900.0, 65.0, 90.0, 18000.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, -2.5]),
    pt("bass_reese", "Basse reese", "Reese bass", "bass", "bass_reese", 0.0, [6.0, 8000.0, 100.0, 120.0, 18000.0, 0.0, 0.0, 0.0, 12.0, 30.0, 0.0, -0.8]),
    pt("bass_pluck", "Basse électrique", "Electric bass", "bass", "bass_pluck", 0.0, [0.5, 8000.0, 100.0, 90.0, 3600.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, -1.0]),
    pt("strings", "Section de cordes", "String section", "strings", "strings", 26.0, [45.0, 8000.0, 100.0, 460.0, 18000.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, -3.0]),
    pt("strings_stac", "Cordes staccato", "Staccato strings", "strings", "strings_stac", 26.0, [3.0, 8000.0, 100.0, 300.0, 18000.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, -4.0]),
    pt("guitar", "Guitare nylon", "Nylon guitar", "guitar", "guitar", 14.0, [0.5, 8000.0, 100.0, 200.0, 18000.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, -1.0]),
    pt("guitar_steel", "Guitare folk", "Steel guitar", "guitar", "guitar_steel", 12.0, [0.5, 8000.0, 100.0, 220.0, 18000.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, -5.0]),
    pt("guitar_drive", "Guitare saturée", "Driven guitar", "guitar", "guitar_clean", 10.0, [0.5, 8000.0, 100.0, 130.0, 4300.0, 0.0, 0.0, 0.0, 88.0, 0.0, 0.0, -3.0]),
    pt("pad_warm", "Pad chaud", "Warm pad", "pad", "pad_warm", 20.0, [60.0, 8000.0, 100.0, 1400.0, 18000.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, -7.0]),
    pt("pad_air", "Pad aérien", "Airy pad", "pad", "pad_air", 26.0, [80.0, 8000.0, 100.0, 1800.0, 18000.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, -7.0]),
    pt("choir", "Chœur synthé", "Synth choir", "pad", "choir", 28.0, [60.0, 8000.0, 100.0, 800.0, 18000.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, -4.5]),
    pt("lead_saw", "Lead scie", "Saw lead", "lead", "lead_saw", 8.0, [2.0, 8000.0, 100.0, 160.0, 18000.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, -6.0]),
    pt("lead_square", "Lead carré", "Square lead", "lead", "lead_square", 8.0, [2.0, 8000.0, 100.0, 100.0, 18000.0, 0.0, 0.0, 0.0, 0.0, 40.0, 12.0, 0.0]),
    pt("lead_flute", "Flûte traversière", "Flute", "wind", "flute", 24.0, [12.0, 8000.0, 100.0, 160.0, 18000.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 1.0]),
    pt("lead_dark", "Lead sombre", "Dark lead", "lead", "lead_dark", 10.0, [3.0, 8000.0, 100.0, 220.0, 18000.0, 0.0, 0.0, 0.0, 10.0, 50.0, 8.0, 1.0]),
    pt("pluck", "Pluck", "Pluck", "synth", "pluck", 10.0, [0.5, 8000.0, 100.0, 220.0, 18000.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, -7.0]),
    pt("pluck_glass", "Pluck verre", "Glass pluck", "synth", "pluck_glass", 16.0, [0.5, 8000.0, 100.0, 500.0, 18000.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, -3.5]),
    pt("brass", "Section de cuivres", "Brass section", "wind", "brass", 24.0, [8.0, 8000.0, 100.0, 180.0, 18000.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, -3.0]),
    pt("violin", "Violon solo", "Solo violin", "strings", "violin", 24.0, [25.0, 8000.0, 100.0, 220.0, 18000.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, -2.0]),
    pt("cello", "Violoncelles", "Cellos", "strings", "cello", 24.0, [40.0, 8000.0, 100.0, 420.0, 18000.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, -4.0]),
    pt("pizzicato", "Cordes pizzicato", "Pizzicato strings", "strings", "pizzicato", 26.0, [0.5, 8000.0, 100.0, 400.0, 18000.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, -5.0]),
    pt("harp", "Harpe", "Harp", "strings", "harp", 24.0, [0.5, 8000.0, 100.0, 900.0, 18000.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, -3.0]),
    pt("contrabass", "Contrebasse", "Double bass", "bass", "contrabass", 10.0, [0.5, 8000.0, 100.0, 110.0, 18000.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, -2.0]),
    pt("guitar_clean", "Guitare électrique", "Electric guitar", "guitar", "guitar_clean", 12.0, [0.5, 8000.0, 100.0, 150.0, 6500.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, -1.0]),
    pt("trumpet", "Trompette", "Trumpet", "wind", "trumpet", 22.0, [6.0, 8000.0, 100.0, 150.0, 18000.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, -1.0]),
    pt("sax", "Saxophone ténor", "Tenor saxophone", "wind", "sax", 18.0, [6.0, 8000.0, 100.0, 160.0, 18000.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0]),
    pt("vibraphone", "Vibraphone", "Vibraphone", "keys", "vibraphone", 18.0, [0.5, 8000.0, 100.0, 700.0, 18000.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, -3.5]),
    pt("guitar_jazz", "Guitare jazz", "Jazz guitar", "guitar", "guitar_jazz", 12.0, [0.5, 8000.0, 100.0, 150.0, 5200.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 4.0]),
    pt("bass_pick", "Basse au médiator", "Picked bass", "bass", "bass_pick", 0.0, [0.5, 8000.0, 100.0, 100.0, 5000.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 1.0]),
    pt("sax_alto", "Saxophone alto", "Alto saxophone", "wind", "sax_alto", 18.0, [8.0, 8000.0, 100.0, 160.0, 18000.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0]),
    pt("epiano_fm", "Piano FM", "FM piano", "keys", "epiano_fm", 14.0, [0.5, 8000.0, 100.0, 240.0, 18000.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0]),
    pt("harpsichord", "Clavecin", "Harpsichord", "keys", "harpsichord", 16.0, [0.5, 8000.0, 100.0, 120.0, 18000.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, -3.0]),
    pt("kalimba", "Kalimba", "Kalimba", "keys", "kalimba", 16.0, [0.5, 8000.0, 100.0, 500.0, 18000.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, -1.0]),
    pt("glock", "Glockenspiel", "Glockenspiel", "keys", "glock", 20.0, [0.5, 8000.0, 100.0, 900.0, 18000.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, -1.0]),
    pt("tubular", "Cloches tubulaires", "Tubular bells", "keys", "tubular", 24.0, [0.5, 8000.0, 100.0, 1200.0, 18000.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, -3.0]),
    pt("zither", "Cithare", "Zither", "guitar", "zither", 20.0, [0.5, 8000.0, 100.0, 400.0, 18000.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 1.0]),
    pt("recorder", "Flûte à bec", "Recorder", "wind", "recorder", 22.0, [8.0, 8000.0, 100.0, 160.0, 18000.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0]),
    pt("harmonica", "Harmonica", "Harmonica", "wind", "harmonica", 16.0, [8.0, 8000.0, 100.0, 140.0, 18000.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, -1.0]),
    pt("clarinet", "Clarinette", "Clarinet", "wind", "clarinet", 22.0, [8.0, 8000.0, 100.0, 160.0, 18000.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, -1.0]),
    pt("oboe", "Hautbois", "Oboe", "wind", "oboe", 22.0, [8.0, 8000.0, 100.0, 160.0, 18000.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0]),
    pt("bassoon", "Basson", "Bassoon", "wind", "bassoon", 22.0, [8.0, 8000.0, 100.0, 160.0, 18000.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, -2.5]),
    pt("horn", "Cor d’harmonie", "French horn", "wind", "horn", 28.0, [10.0, 8000.0, 100.0, 200.0, 18000.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, -2.0]),
    pt("trombone", "Trombone", "Trombone", "wind", "trombone", 24.0, [8.0, 8000.0, 100.0, 180.0, 18000.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, -3.5]),
    pt("ocarina", "Ocarina", "Ocarina", "wind", "ocarina", 24.0, [8.0, 8000.0, 100.0, 160.0, 18000.0, 0.0, 0.0, 0.0, 0.0, 0.0, 16.0, 0.0]),
    pt("viola", "Altos", "Violas", "strings", "viola", 24.0, [40.0, 8000.0, 100.0, 420.0, 18000.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, -4.0]),
    pt("dantranh", "Dan tranh", "Dan tranh", "guitar", "dantranh", 18.0, [0.5, 8000.0, 100.0, 500.0, 18000.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 2.0]),
    pt("strumstick", "Strumstick", "Strumstick", "guitar", "strumstick", 12.0, [0.5, 8000.0, 100.0, 220.0, 18000.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 2.0]),
    pt("bass_fm", "Basse FM", "FM bass", "bass", "bass_fm", 0.0, [0.5, 8000.0, 100.0, 90.0, 18000.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 2.5]),
    pt("organ_rotary", "Orgue rotatif", "Rotary organ", "keys", "organ_rotary", 12.0, [3.0, 8000.0, 100.0, 90.0, 18000.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, -2.5]),
    pt("strings_synth", "Cordes synthé", "Synth strings", "synth", "strings_synth", 20.0, [30.0, 8000.0, 100.0, 500.0, 18000.0, 0.0, 0.0, 14.0, 0.0, 0.0, 0.0, 0.0]),
    pt("brass_synth", "Cuivres synthé", "Synth brass", "synth", "brass_synth", 14.0, [6.0, 8000.0, 100.0, 200.0, 18000.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 1.0]),
    pt("pad_dark", "Pad sombre", "Dark pad", "pad", "pad_dark", 24.0, [80.0, 8000.0, 100.0, 1600.0, 18000.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, -7.5]),
    pt("choir_ooh", "Chœur « ou »", "“Ooh” choir", "pad", "choir_ooh", 28.0, [40.0, 8000.0, 100.0, 700.0, 18000.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, -2.5]),
    pt("lead_theremin", "Thérémine", "Theremin", "lead", "lead_theremin", 18.0, [10.0, 8000.0, 100.0, 180.0, 18000.0, 0.0, 0.0, 0.0, 0.0, 60.0, 0.0, 0.0]),
    pt("lab", "Synthé réglable", "Tweakable synth", "synth", "", 12.0, [3.0, 600.0, 70.0, 220.0, 5200.0, 18.0, 30.0, 14.0, 6.0, 0.0, 0.0, -9.0])];
/// Le synthé réglable (lab.rs) : seul son sans banque d'échantillons, ses ondes viennent d'AKWF.
pub const LAB: usize = 62;
pub const KIT_BANK: [&str; 12] = ["kit_808", "kit_trap", "kit_club", "kit_boombap", "kit_lofi", "kit_acoustic", "kit_drill", "kit_rnb", "kit_electro", "kit_perc", "kit_rock", "kit_jazz"];
fn defs(i: usize) -> [f32; 27] { let q = &PATCHES[i]; let mut p = [0.0; 27]; p[..12].copy_from_slice(&q.p); p[12] = q.room; if i == LAB { p[13..].copy_from_slice(&crate::lab::LD); } p }

/// Durée du fondu qui raccorde la fin d'une boucle à son début, en échantillons.
fn seam(z: &Zone, sr: f32) -> f64 { (0.25 * sr as f64).min((z.le - z.ls) * 0.45) }
/// Ressemblance (-0,6 à 1) des deux passages fondus au tour de boucle. Deux ondes identiques s'ajoutent, deux ondes sans rapport se mélangent : sans ce dosage, une note tenue gonfle de 3 dB à chaque tour.
fn likeness(b: &Bank, z: &Zone) -> f32 {
    if z.le <= z.ls || z.le <= 0.0 { return 0.0; } let n = seam(z, b.sr) as i64; let ll = (z.le - z.ls).round() as i64; let e = z.le as i64; let (mut xy, mut xx, mut yy) = (0f32, 1e-9f32, 1e-9f32);
    for i in (e - n..e).step_by(3) { for c in 0..b.ch { let (x, y) = (b.at(i, c), b.at(i - ll, c)); xy += x * y; xx += x * x; yy += y * y; } } (xy / (xx * yy).sqrt()).clamp(-0.6, 1.0)
}

struct MV { z: usize, pos: f64, note: u8, tune: f32, gl: f32, vel: f32, g: f32, amp: f32, st: u8, t: f32, held: bool, sus: bool, rel: bool, fe: f32, svf: [Svf; 2], age: u32 }
pub struct Synth { lab: Option<Box<crate::lab::Lab>>, pub patch: usize, pub p: [f32; 27], pub bank: Option<Rc<Bank>>, pub zones: Vec<Zone>, mv: Vec<MV>, layered: bool, lastz: Option<usize>, lastn: u8, lastt: f32, now: f32, ped: bool, rng: Rng, room: Option<Box<dyn crate::fx::Fx>>, rb: [Vec<f32>; 2], lfo: Lfo, clock: u32, pub bend: f32 }
impl Synth {
    pub fn new() -> Self { Self { lab: None, patch: 0, p: defs(0), bank: None, zones: vec![], mv: Vec::with_capacity(64), layered: false, lastz: None, lastn: 0, lastt: -9.0, now: 0.0, ped: false, rng: Rng(0x5EED), room: None, rb: [vec![0.0; BLOCK], vec![0.0; BLOCK]], lfo: Lfo::default(), clock: 0, bend: 0.0 } }
    pub fn load(&mut self, i: usize) { self.patch = i.min(PATCHES.len() - 1); self.p = defs(self.patch); self.lab = if self.patch == LAB { Some(Box::new(crate::lab::Lab::new())) } else { None }; self.bank = None; self.zones.clear(); self.mv.clear(); }
    pub fn set_bank(&mut self, b: Rc<Bank>, z: Vec<Zone>) { self.layered = z.iter().any(|q| !q.rel && q.v1 < 0.99); self.zones = z; for q in self.zones.iter_mut() { q.lc = likeness(&b, q); } self.bank = Some(b); self.kill(); }
    /// Tant que la banque n'est pas là, la note reste muette : mieux vaut un court silence qu'un autre son.
    pub fn on(&mut self, n: u8, vel: f32, sr: f32) {
        if let Some(x) = &mut self.lab { x.on(n, vel, &self.p); return; } if self.zones.is_empty() { return; }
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
    pub fn pedal(&mut self, on: bool) { if let Some(x) = &mut self.lab { x.pedal(on); return; } self.ped = on; if !on { for i in 0..self.mv.len() { if self.mv[i].sus { self.release(i); } } } }
    fn play(&mut self, l: &mut [f32], r: &mut [f32], sr: f32) {
        if let Some(x) = &mut self.lab { x.play(l, r, sr, &self.p, self.bend); return; } let b = match &self.bank { Some(b) => b.clone(), None => return }; let p = self.p; let ca = 1.0 - coef(p[0] * 0.35, sr); let cd = coef(p[1] * 0.35, sr); let cr = coef(p[3] * 0.3, sr); let cfe = coef(p[1] * 0.3, sr); let gl = coef(p[9] * 0.3, sr); let sus = p[2] * 0.01; let g = db(p[11]) * 1.25; let dg = db(p[8] * 0.45); let dm = 1.0 / (1.0 + p[8] * 0.045); let k = (b.sr / sr) as f64; let ph0 = self.lfo.ph; let lay = self.layered;
        for v in self.mv.iter_mut() { let z = self.zones[v.z]; let mut lf = Lfo { ph: ph0 }; let loops = z.le > z.ls && z.le > 0.0; let ll = z.le - z.ls; let xf = seam(&z, b.sr); let mut st = 0.0f64; let mut flt = false;
            for i in 0..l.len() {
                let vb = sin1(lf.step(5.4, sr)) * p[10] * 0.003 * (v.t * 2.0).min(1.0); v.gl *= gl; v.t += 1.0 / sr;
                if i % 16 == 0 { st = k * exp2f((v.note as f32 + v.gl + v.tune + vb + self.bend - z.root) / 12.0) as f64; let base = if lay || v.rel { 20000.0 } else { 1700.0 * exp2f(v.vel * 3.9) }; let fc = base.min(p[4] * exp2f(p[6] * 0.05 * v.fe * (0.4 + 0.6 * v.vel))); flt = fc < 17000.0 || p[5] > 1.0; if flt { for q in v.svf.iter_mut() { q.set(fc, 0.7 + p[5] * 0.08, sr); } } }
                match v.st { 1 => { v.amp += ca * (1.05 - v.amp); if v.amp >= 1.0 { v.amp = 1.0; v.st = 2; } } 2 => { if !v.rel { v.amp = sus + cd * (v.amp - sus); } } _ => { v.amp *= cr; } } v.fe *= cfe;
                if v.amp < 2e-4 && v.st != 1 || v.pos >= z.b { v.st = 9; break; }
                let mut o = [b.read(v.pos, 0), b.read(v.pos, 1)];
                if loops && v.pos > z.le - xf { let x = ((v.pos - (z.le - xf)) / xf) as f32; let q = v.pos - ll; let (a, c) = ((x * 0.25 + 0.25), x * 0.25); let (ga, gc) = (sin1(a), sin1(c)); let k = 1.0 / (1.0 + 2.0 * z.lc * ga * gc).sqrt(); let (ga, gc) = (ga * k, gc * k); for c in 0..2 { o[c] = o[c] * ga + b.read(q, c) * gc; } }
                v.pos += st; if loops && v.pos >= z.le { v.pos -= ll; }
                let a = v.amp * v.g * g; for c in 0..2 { let mut y = o[c]; if flt { y = v.svf[c].run(y).0; } if p[8] > 0.1 { y = (y * dg * (0.4 + 0.6 * v.vel)).tanh() * dm * 0.9; } if c == 0 { l[i] += y * a; } else { r[i] += y * a; } }
            } }
        self.mv.retain(|v| v.st != 9); self.lfo.ph = (ph0 + 5.4 / sr * l.len() as f32).fract();
    }
    pub fn off(&mut self, n: u8) { if let Some(x) = &mut self.lab { x.off(n); return; } let ped = self.ped; for i in 0..self.mv.len() { if self.mv[i].held && self.mv[i].note == n { if ped { self.mv[i].sus = true; self.mv[i].held = false; } else { self.release(i); } } } }
    pub fn all_off(&mut self) { if let Some(x) = &mut self.lab { x.all_off(); return; } for i in 0..self.mv.len() { if self.mv[i].held || self.mv[i].sus { self.release(i); } } }
    pub fn kill(&mut self) { if let Some(x) = &mut self.lab { x.kill(); } self.mv.clear(); self.room = None; }
    pub fn run(&mut self, l: &mut [f32], r: &mut [f32], sr: f32) {
        self.now += l.len() as f32 / sr; let n = l.len(); if self.p[12] < 0.5 { self.play(l, r, sr); return; }
        // Pièce : le son sec part aussi dans une petite réverbe commune à toutes les notes.
        let (mut a, mut b) = (std::mem::take(&mut self.rb[0]), std::mem::take(&mut self.rb[1])); a[..n].fill(0.0); b[..n].fill(0.0); self.play(&mut a[..n], &mut b[..n], sr); for i in 0..n { l[i] += a[i]; r[i] += b[i]; }
        let w = self.p[12] * 0.0075; let fx = self.room.get_or_insert_with(|| { let mut f = crate::fx::mk("rev_room", sr); for (i, v) in [10.0, 0.95, 48.0, 42.0, 160.0, 9000.0, 100.0, 0.0].iter().enumerate() { f.set(i, *v); } f });
        fx.run(&mut a[..n], &mut b[..n], &crate::fx::Ctx { sr, bpm: 120.0, beat: 0.0, playing: false, sc: None }); for i in 0..n { l[i] += a[i] * w; r[i] += b[i] * w; } self.rb = [a, b];
    }
}

pub const PADS: [(&str, &str); 12] = [("Kick", "Kick"), ("Rim", "Rim"), ("Snare", "Snare"), ("Clap", "Clap"), ("Tom grave", "Low tom"), ("Tom médium", "Mid tom"), ("Tom aigu", "High tom"), ("Charley fermé", "Closed hat"), ("Charley ouvert", "Open hat"), ("Crash", "Crash"), ("Ride", "Ride"), ("Shaker", "Shaker")];
pub const KITS: [(&str, &str, &str); 12] = [("808", "Kit 808", "808 kit"), ("trap", "Trap", "Trap"), ("club", "Club", "Club"), ("boombap", "Boom bap", "Boom bap"), ("lofi", "Lo-fi", "Lo-fi"), ("acoustic", "Acoustique", "Acoustic"), ("drill", "Drill", "Drill"), ("rnb", "R&B", "R&B"), ("electro", "Électro", "Electro"), ("perc", "Percussions", "Percussion"), ("rock", "Rock", "Rock"), ("jazz", "Jazz aux balais", "Jazz brushes")];
struct Hit { pad: usize, pos: f64, vel: f32, fade: f32, z: Option<usize>, hold: bool, s: Option<Rc<Sample>> }
pub struct Drums { pub bank: Option<Rc<Bank>>, pub zones: Vec<Zone>, seq: u32, pub kit: usize, hits: Vec<Hit>, pub pp: [[f32; 4]; 12], pub own: [Option<Rc<Sample>>; 12] }
impl Drums {
    pub fn new() -> Self { Self { bank: None, zones: vec![], seq: 0, kit: 0, hits: Vec::with_capacity(64), pp: [[0.0, 0.0, 0.0, 100.0]; 12], own: Default::default() } }
    pub fn load(&mut self, k: usize) { self.kit = k; self.bank = None; self.zones.clear(); self.hits.clear(); }
    /// Une force supérieure à 1,5 (force + 2) marque une note dont la longueur compte : `off` coupera le son.
    pub fn on(&mut self, n: u8, vel: f32, sr: f32) { let hold = vel > 1.5; let vel = if hold { vel - 2.0 } else { vel }; let p = (n as i32 - 36).rem_euclid(12) as usize; self.seq += 1; let own = self.own[p].clone(); let z = if own.is_some() { None } else { pick(&self.zones, 36 + p as u8, vel, self.seq, None, false) }; let _ = sr; if own.is_none() && z.is_none() { return; } for h in self.hits.iter_mut() { if h.pad == p || (h.pad == 8 && p == 7) { h.fade = h.fade.min(0.999); } } if self.hits.len() < 60 { self.hits.push(Hit { pad: p, pos: z.map_or(0.0, |z| self.zones[z].a), vel, fade: 1.0, z, hold, s: own }); } }
    pub fn off(&mut self, n: u8) { let p = (n as i32 - 36).rem_euclid(12) as usize; if let Some(h) = self.hits.iter_mut().rev().find(|h| h.pad == p) { if h.hold { h.hold = false; h.fade = h.fade.min(0.999); } } }
    pub fn kill(&mut self) { self.hits.clear(); }
    /// pp : volume dB, pan, accordage (demi-tons), tenue %.
    pub fn run(&mut self, l: &mut [f32], r: &mut [f32], sr: f32) { let rel = coef(6.0, sr);
        for h in self.hits.iter_mut() { if let Some(s) = &h.s { let q = self.pp[h.pad]; let st = (q[2] / 12.0).exp2() as f64 * (s.sr / sr) as f64; let g = db(q[0]) * (0.08 + 0.92 * h.vel.powf(1.5)) * 0.8; let (gl, gr) = (g * (1.0 - (q[1] * 0.01).max(0.0)), g * (1.0 + (q[1] * 0.01).min(0.0))); let len = s.len() as f64; let end = len * (q[3] * 0.01).clamp(0.05, 1.0) as f64;
                for i in 0..l.len() { if h.pos >= end { h.fade *= rel; } if h.pos + 1.0 >= len || h.fade < 1e-3 { h.fade = 0.0; break; } if h.fade < 1.0 { h.fade *= rel; } l[i] += s.read(0, h.pos) * h.fade * gl; r[i] += s.read(1, h.pos) * h.fade * gr; h.pos += st; } continue; }
            if let (Some(z), Some(bk)) = (h.z, &self.bank) { let z = self.zones[z]; let q = self.pp[h.pad]; let st = ((q[2] + 60.0 - z.root) / 12.0).exp2() as f64 * (bk.sr / sr) as f64; let g = z.g * db(q[0]) * (0.08 + 0.92 * h.vel.powf(1.5)) * [1.0, 0.55, 0.95, 0.8, 0.9, 0.85, 0.85, 0.36, 0.42, 0.6, 0.4, 0.34][h.pad]; let (gl, gr) = (g * (1.0 - (q[1] * 0.01).max(0.0)), g * (1.0 + (q[1] * 0.01).min(0.0))); let end = z.a + (z.b - z.a) * (q[3] * 0.01).clamp(0.05, 1.0) as f64;
                for i in 0..l.len() { if h.pos >= end { h.fade *= rel; } if h.pos >= z.b || h.fade < 1e-3 { h.fade = 0.0; break; } if h.fade < 1.0 { h.fade *= rel; } l[i] += bk.read(h.pos, 0) * h.fade * gl; r[i] += bk.read(h.pos, 1) * h.fade * gr; h.pos += st; } continue; } }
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
/// Instrument fourni de l'extérieur (plugin, dans l'application Windows). Il reçoit le bloc entier, avec la place exacte de chaque note.
pub trait ExtInst { fn on(&mut self, n: u8, v: f32); fn off(&mut self, n: u8); fn all_off(&mut self); /** Les notes suivantes tombent sur l'échantillon `i` du bloc. */ fn a(&mut self, i: usize); fn run(&mut self, l: &mut [f32], r: &mut [f32], c: &crate::fx::Ctx); fn lat(&self) -> usize; }
pub enum Inst { None, Synth(Synth), Drums(Drums), Sampler(Sampler), Ext(Box<dyn ExtInst>) }
impl Inst {
    pub fn on(&mut self, n: u8, v: f32, sr: f32) { match self { Inst::Synth(s) => s.on(n, v, sr), Inst::Drums(s) => s.on(n, v, sr), Inst::Sampler(s) => s.on(n, v, sr), Inst::Ext(s) => s.on(n, v), _ => {} } }
    pub fn off(&mut self, n: u8) { match self { Inst::Synth(s) => s.off(n), Inst::Drums(s) => s.off(n), Inst::Sampler(s) => s.off(n), Inst::Ext(s) => s.off(n), _ => {} } }
    pub fn all_off(&mut self) { match self { Inst::Synth(s) => s.all_off(), Inst::Sampler(s) => s.all_off(), Inst::Ext(s) => s.all_off(), _ => {} } }
    pub fn kill(&mut self) { match self { Inst::Synth(s) => s.kill(), Inst::Drums(s) => s.kill(), Inst::Sampler(s) => s.kill(), Inst::Ext(s) => s.all_off(), _ => {} } }
    pub fn run(&mut self, l: &mut [f32], r: &mut [f32], sr: f32) { match self { Inst::Synth(s) => s.run(l, r, sr), Inst::Drums(s) => s.run(l, r, sr), Inst::Sampler(s) => s.run(l, r, sr), _ => {} } }
    pub fn lat(&self) -> usize { if let Inst::Ext(s) = self { s.lat() } else { 0 } }
}
pub fn inst_json() -> String {
    let mut o = String::from("{\"patches\":["); for (i, p) in PATCHES.iter().enumerate() { if i > 0 { o.push(','); } o += &format!("{{\"id\":\"{}\",\"fr\":\"{}\",\"en\":\"{}\",\"cat\":\"{}\",\"bank\":\"{}\",\"p\":{:?}}}", p.id, p.fr, p.en, p.cat, p.bank, &defs(i)[..if i == LAB { 27 } else { 13 }]); }
    o += "],\"params\":["; for (i, q) in SP.iter().enumerate() { if i > 0 { o.push(','); } o += &format!("{{\"k\":\"{}\",\"fr\":\"{}\",\"en\":\"{}\",\"min\":{},\"max\":{},\"def\":0,\"unit\":\"{}\",\"t\":{}}}", q.0, q.1, q.2, q.3, q.4, q.5, q.6); }
    o += "],\"lab\":["; for (i, q) in crate::lab::LP.iter().enumerate() { if i > 0 { o.push(','); } o += &format!("{{\"k\":\"{}\",\"fr\":\"{}\",\"en\":\"{}\",\"min\":{},\"max\":{},\"def\":{},\"unit\":\"{}\",\"t\":{}}}", q.0, q.1, q.2, q.3, q.4, crate::lab::LD[i], q.5, q.6); }
    o += "],\"kits\":["; for (i, q) in KITS.iter().enumerate() { if i > 0 { o.push(','); } o += &format!("{{\"id\":\"{}\",\"fr\":\"{}\",\"en\":\"{}\",\"bank\":\"{}\"}}", q.0, q.1, q.2, KIT_BANK[i]); }
    o += "],\"pads\":["; for (i, q) in PADS.iter().enumerate() { if i > 0 { o.push(','); } o += &format!("{{\"fr\":\"{}\",\"en\":\"{}\"}}", q.0, q.1); } o += "]}"; let _ = PI; o
}

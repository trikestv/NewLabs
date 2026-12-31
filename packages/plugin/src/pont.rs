//! Ce que la page demande, et ce que le plugin lui répond. Du texte JSON dans les deux sens : `packages/plugin` et `apps/web/src/plugin` doivent rester d'accord.
use crate::{modele::*, partage, rack::*}; use serde::Deserialize; use serde_json::{json, Value}; use std::sync::{atomic::{AtomicU32, AtomicUsize, Ordering::{Acquire, Relaxed}}, Arc};
/// Ce que le logiciel doit apprendre d'un geste fait dans la page.
pub trait Hote { /** Numéro public et valeur normalisée. */ fn change(&self, id: u32, v: f64); fn relis(&self, s: Suite); }
#[derive(Deserialize)] struct Demande { o: String, #[serde(default)] e: Option<Etat>, #[serde(default)] uid: Option<String>, #[serde(default)] sp: bool, /** Bandes du son pour la mascotte. */ #[serde(default)] ba: bool, /** Calibration : le son qui entre. */ #[serde(default)] ca: bool, #[serde(default)] x: Option<String>, /** Réglages changés un par un : numéro et valeur. */ #[serde(default)] r: Vec<(u32, f32)>, #[serde(default)] pre: Option<String>, #[serde(default)] sc: Vec<i32>, /** Date des presets déjà lus par la page. */ #[serde(default)] d: f64 }
pub struct Pont { pub p: Arc<Partage>, /** Change quand le logiciel remet un projet : la page relit tout. */ pub neuf: AtomicU32, vu: AtomicU32, lu: AtomicUsize }
impl Pont {
    pub fn new(p: Arc<Partage>) -> Self { Self { p, neuf: AtomicU32::new(0), vu: AtomicU32::new(0), lu: AtomicUsize::new(0) } }
    /// Projet ouvert ou réglage prêt choisi dans le logiciel.
    pub fn charge(&self, x: &str) -> bool { let Ok(e) = serde_json::from_str::<Etat>(x) else { return false }; self.p.remplace(e, true); self.neuf.fetch_add(1, Relaxed); true }
    pub fn garde(&self) -> String { serde_json::to_string(&self.p.etat()).unwrap_or_default() }
    fn tout(&self) -> Value { json!({ "t": "etat", "e": self.p.etat(), "v": env!("CARGO_PKG_VERSION"), "sr": self.p.sr() }) }
    /// Une demande de la page. `h` : le logiciel, prévenu de ce qui change.
    pub fn recoit(&self, m: &str, h: &dyn Hote) -> Vec<Value> {
        let Ok(d) = serde_json::from_str::<Demande>(m) else { return vec![] };
        match d.o.as_str() {
            "pret" => { self.vu.store(self.neuf.load(Relaxed), Relaxed); vec![self.tout(), self.presets()] }
            "etat" => { let Some(e) = d.e else { return vec![] }; let (regles, s) = self.p.remplace(e, false); for (r, v) in regles { if let Some(b) = self.p.borne(r).filter(|b| !b.cache()) { h.change(numero(r), b.vers(v)); } } if s.noms { h.relis(s); } vec![] }
            "regle" => { let l: Vec<(usize, f32)> = d.r.iter().filter_map(|(n, v)| Some((rang(*n)?, *v))).collect(); for (r, v) in self.p.regle(&l, d.pre, &d.sc) { if let Some(b) = self.p.borne(r).filter(|b| !b.cache()) { h.change(numero(r), b.vers(v)); } } vec![] }
            "tic" => self.tic(&d, h), "presets" => if d.d > 0.0 && d.d == partage::date() { /* rien de neuf : la page garde ce qu'elle a, sans attendre */ vec![json!({ "t": "presets", "d": d.d })] } else { vec![self.presets()] },
            "presets_ecris" => match partage::ecris(d.x.as_deref().unwrap_or("")) { Ok(()) => vec![json!({ "t": "presets_ok", "d": partage::date() })], Err(e) => vec![json!({ "t": "souci", "m": e })] },
            _ => vec![],
        }
    }
    fn presets(&self) -> Value { json!({ "t": "presets", "x": partage::lis(), "d": partage::date() }) }
    /// Trente fois par seconde tant que la fenêtre est ouverte : niveaux, sonde, spectre demandé, automation.
    fn tic(&self, d: &Demande, h: &dyn Hote) -> Vec<Value> {
        let n = self.neuf.load(Relaxed); let mut o = vec![]; if self.vu.swap(n, Relaxed) != n { o.push(self.tout()); } let c = self.p.absorbe(); self.p.regarde(d.uid.as_deref()); if self.p.retard_change() { h.relis(Suite { noms: false, retard: true }); }
        let m = &self.p.mes; let f = |a: &AtomicU32| { let v = f32::from_bits(a.swap(0, Relaxed)); (v * 1e5).round() / 1e5 }; let s = |a: &AtomicU32| f32::from_bits(a.load(Relaxed)); let mut v = json!({ "t": "m", "c": [f(&m.cr[0]), f(&m.cr[1]), f(&m.cr[2]), f(&m.cr[3])], "s": [s(&m.sonde[0]), s(&m.sonde[1])], "j": m.joue.load(Relaxed), "b": s(&m.bpm), "k": f64::from_bits(m.temps.load(Relaxed)), "r": m.retard.load(Relaxed) });
        if d.sp || d.ba { let x = spectre(m); if d.sp { v["sp"] = x.iter().map(|x| x.round() as i32).collect::<Vec<_>>().into(); } if d.ba { v["ba"] = bandes(&x, self.p.sr()).to_vec().into(); } } if !c.is_empty() { v["p"] = c.iter().map(|(r, x)| json!([numero(*r), x])).collect::<Vec<_>>().into(); }
        if d.ca { v["ca"] = self.micro().into(); } else { m.capte.store(false, Relaxed); } o.push(v); o
    }
    /// Le son entré depuis la dernière demande, en 16 bits, écrit en base 64. La première demande ne fait qu'ouvrir l'oreille.
    fn micro(&self) -> String {
        let m = &self.p.mes; let n = m.prises.load(Acquire); if !m.capte.swap(true, Relaxed) { self.lu.store(n, Relaxed); return String::new(); }
        let a = self.lu.swap(n, Relaxed).max(n.saturating_sub(MICRO - 4096)); base64((a..n).flat_map(|i| ((f32::from_bits(m.micro[i & (MICRO - 1)].load(Relaxed)).clamp(-1.0, 1.0) * 32767.0) as i16).to_le_bytes()))
    }
}
pub fn base64(x: impl Iterator<Item = u8>) -> String { const T: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/"; let v: Vec<u8> = x.collect(); let mut o = String::with_capacity(v.len().div_ceil(3) * 4); for c in v.chunks(3) { let n = (c[0] as u32) << 16 | (*c.get(1).unwrap_or(&0) as u32) << 8 | *c.get(2).unwrap_or(&0) as u32; for k in 0..4 { o.push(if k <= c.len() { T[(n >> (18 - 6 * k)) as usize & 63] as char } else { '=' }); } } o }

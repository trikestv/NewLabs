//! Pont vers le moteur, comme `packages/audio-engine/src/core.js` : mêmes ordres, mêmes réponses. Si l'un change, change l'autre.
use newlabs_dsp::{dsp::BLOCK, engine::Engine, ffi, inst::{Bank, Inst, Sample}, fx::{Ctx, Fx, Slot}}; use std::rc::Rc;

/// Un ordre de la page. Les gros tableaux arrivent déjà rangés : le fil audio n'a rien à copier.
pub enum Ordre { Appel(String, Vec<f64>), Tampon(Vec<f64>, String, Vec<f64>), Son(usize, Sample), Banque(usize, Bank), /** Une grosse banque arrive par bouts : numéro, voies, fréquence, taille totale. */ BanqueDebut(usize, usize, f32, usize), /** Numéro, position, données. */ BanqueBout(usize, usize, Vec<i16>), Mono(bool), Prise(bool), FinPrise, /** Rien ne joue depuis un moment : la carte son se repose, et l'ordinateur peut se mettre en veille. */ Veille(bool), /** Rend le son à NewLabs s'il a été coupé dans le mélangeur de Windows. */ Remet, Demande(f64, String, Vec<f64>), /** Interne : le micro vient d'être branché (anneau, fréquence, taille d'un paquet) ou débranché. */ Micro(Option<(std::sync::Arc<crate::flux::Anneau>, f64, usize)>), /** Plugin demandé par la page : son numéro, la piste, la place dans la chaîne (aucune : c'est l'instrument). */ Vst(u32, i32, Option<usize>), /** Interne : le même, avec sa moitié audio. Absente, une case vide garde l'ordre de la chaîne. */ Greffe(i32, Option<usize>, Option<Box<crate::vst::Greffon>>) }
/// Ce que le moteur renvoie à la page.
#[derive(Debug, Clone, PartialEq)]
pub enum Retour { Mesure { b: f64, roll: f64, cin: f64, m: Vec<f32>, sp: Vec<f32>, load: f32, /** retard ajouté entre le micro et le moteur, en secondes */ mic: f64 }, Prise { b: f64, wrap: bool, l: Vec<f32>, r: Option<Vec<f32>> }, FinPrise, Reponse(f64, f64), Perdu(String), MicroPerdu(String), /** Windows a changé de sortie par défaut, ou de micro (`true`). */ Change(bool), /** NewLabs est coupé dans le mélangeur de Windows. */ Muet, /** La carte a manqué de son plusieurs fois de suite. */ Craque }
/// Case d'un plugin introuvable : le son passe tel quel.
struct Rien; impl Fx for Rien { fn set(&mut self, _i: usize, _v: f32) {} fn run(&mut self, _l: &mut [f32], _r: &mut [f32], _c: &Ctx) {} }
struct Rec { l: Vec<f32>, r: Vec<f32>, b: f64, w: f64, st: bool }
/// Micro mono branché sur une entrée stéréo : garde le côté qui porte le son, ou la moyenne des deux.
struct Centre { a: f32, b: f32, x: f32, y: f32, o: [f32; BLOCK] }
impl Centre { fn run(&mut self, a: &[f32], b: &[f32]) -> [f32; BLOCK] {
    let max = |v: &[f32]| v.iter().fold(0f32, |m, x| m.max(x.abs())); self.a = max(a).max(self.a * 0.995); self.b = max(b).max(self.b * 0.995); let hi = self.a.max(self.b); let one = hi > 1e-3 && self.a.min(self.b) < hi * 0.08;
    let (x, y) = if hi <= 1e-3 { (self.x, self.y) } else if one { let g = if self.a > self.b { 1.0 } else { 0.0 }; (g, 1.0 - g) } else { (0.5, 0.5) };
    for i in 0..BLOCK { self.x += (x - self.x) * 0.004; self.y += (y - self.y) * 0.004; self.o[i] = a[i] * self.x + b[i] * self.y; } self.o } }

pub struct Coeur { pub sr: f32, mono: bool, mi: Centre, rec: Option<Rec>, k: usize, charge: f32, attente: f64 }
impl Coeur {
    /// À créer sur le fil qui va s'en servir : le moteur appartient à ce fil.
    pub fn new(sr: f32) -> Self { sans_denormaux(); ffi::appelle("init", &[sr as f64]); Self { sr, mono: true, mi: Centre { a: 0.0, b: 0.0, x: 0.5, y: 0.5, o: [0.0; BLOCK] }, rec: None, k: 0, charge: 0.0, attente: 0.0 } }
    pub fn moteur(&self) -> &'static mut Engine { ffi::e() }
    fn f(nom: &str, a: &[f64]) -> f64 { ffi::appelle(nom, a).unwrap_or(0.0) }
    pub fn ordre(&mut self, o: Ordre, dehors: &mut dyn FnMut(Retour)) {
        match o {
            Ordre::Appel(n, a) => { Self::f(&n, &a); }
            Ordre::Tampon(b, n, a) => { ffi::tampon(&b); Self::f(&n, &a); }
            Ordre::Son(id, s) => { let v = &mut ffi::e().smp; if v.len() <= id { v.resize_with(id + 1, || None); } v[id] = Some(Rc::new(s)); }
            Ordre::Banque(id, b) => { let v = &mut ffi::e().banks; if v.len() <= id { v.resize_with(id + 1, || None); } v[id] = Some(Rc::new(b)); }
            Ordre::Mono(m) => self.mono = m,
            Ordre::Prise(st) => self.rec = Some(Rec { l: Vec::with_capacity(4096 + BLOCK), r: Vec::with_capacity(4096 + BLOCK), b: -1.0, w: Self::f("wraps", &[]), st }),
            Ordre::FinPrise => { self.vide(false, dehors); self.rec = None; dehors(Retour::FinPrise); }
            Ordre::Micro(_) | Ordre::Veille(_) | Ordre::Remet | Ordre::Vst(..) | Ordre::BanqueDebut(..) | Ordre::BanqueBout(..) => {}
            Ordre::Greffe(id, at, g) => { let sr = self.sr; if let Some(t) = ffi::e().track(id) { match at { Some(i) => { let i = i.min(t.slots.len()); let fx: Box<dyn Fx> = match g { Some(g) => g, None => Box::new(Rien) }; t.slots.insert(i, Slot::ext(fx, sr)); } None => t.inst = match g { Some(g) => Inst::Ext(g), None => Inst::None } } } }
            Ordre::Demande(id, n, a) => dehors(Retour::Reponse(id, Self::f(&n, &a))),
        }
    }
    fn vide(&mut self, wrap: bool, dehors: &mut dyn FnMut(Retour)) { if let Some(r) = &mut self.rec { if r.l.is_empty() { return; } let neuf = || Vec::with_capacity(4096 + BLOCK); let l = std::mem::replace(&mut r.l, neuf()); let d = std::mem::replace(&mut r.r, neuf()); dehors(Retour::Prise { b: r.b, wrap, l, r: r.st.then_some(d) }); r.b = -1.0; } }
    /// 128 échantillons. `entree` : gauche puis droite du micro, ou rien.
    pub fn bloc(&mut self, entree: Option<(&[f32], &[f32])>, l: &mut [f32], r: &mut [f32], dehors: &mut dyn FnMut(Retour)) {
        let e = ffi::e(); match entree { Some((a, b)) if self.mono => { let m = self.mi.run(a, b); e.input[0].copy_from_slice(&m); e.input[1].copy_from_slice(&m); } Some((a, b)) => { e.input[0].copy_from_slice(a); e.input[1].copy_from_slice(b); } None => { e.input[0].fill(0.0); e.input[1].fill(0.0); } }
        let (b, roll) = if self.rec.is_some() { (e.beat(), e.playing && e.countin <= 0.0) } else { (0.0, false) };
        e.process(); l.copy_from_slice(&e.out[0]); r.copy_from_slice(&e.out[1]);
        if roll { let w = e.wrapped as f64; let mut plein = false; let mut tour = false; if let Some(q) = &mut self.rec { if q.b < 0.0 { q.b = b; } q.l.extend_from_slice(&e.input[0]); q.r.extend_from_slice(&e.input[1]); tour = w != q.w; q.w = w; plein = q.l.len() >= 4096 || tour; } if plein { self.vide(tour, dehors); } }
        self.k += BLOCK; if self.k as f32 >= self.sr / 30.0 { self.k = 0; dehors(self.mesure()); }
    }
    pub fn charge(&mut self, c: f32) { self.charge = c; } pub fn attente(&mut self, s: f64) { self.attente += (s - self.attente) * if self.attente == 0.0 { 1.0 } else { 0.05 }; }
    fn mesure(&self) -> Retour { Self::f("meters", &[]); let m = ffi::floats().to_vec(); Self::f("spectrum", &[]); Retour::Mesure { b: Self::f("beat", &[]), roll: Self::f("rolling", &[]), cin: Self::f("counting", &[]), m, sp: ffi::floats().to_vec(), load: self.charge, mic: self.attente } }
}
/// Rend tout ce que le moteur tenait (pistes, sons, plugins) avant la fin du fil, et pas pendant.
impl Drop for Coeur { fn drop(&mut self) { ffi::oublie(); } }
/// Les nombres minuscules (fins de réverbe) ralentissent beaucoup un processeur : ce fil les compte comme zéro.
pub fn sans_denormaux() { #[cfg(target_arch = "x86_64")] unsafe { let mut m: u32 = 0; std::arch::asm!("stmxcsr [{}]", in(reg) &mut m, options(nostack)); m |= 0x8040; std::arch::asm!("ldmxcsr [{}]", in(reg) &m, options(nostack)); } }

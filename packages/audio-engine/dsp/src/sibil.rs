//! DeEsser sur mesure : adoucit les « S » et les « CH » séparément, à partir du profil mesuré pendant la calibration (`apps/web/src/sibil.ts`).
//! Aucun retard : la consonne se reconnaît au rapport entre ses bandes et le grave de la voix, jamais à son volume seul. On retire du son une cloche accordée, dosée en douceur : les filtres eux-mêmes ne bougent pas, donc aucun clic.
use super::*;
pub const CACHE: u8 = 6;
fn h(k: &'static str, min: f32, max: f32, def: f32) -> P { P { k, fr: "", en: "", min, max, def, unit: "", t: CACHE } }
/// Réglages montrés, puis profil de voix (caché, écrit par la calibration). L'ordre sert d'index dans `Sibil`.
pub fn reglages() -> Vec<P> { vec![
    p("amt", "Intensité", "Amount", 0.0, 100.0, 50.0, "%", LIN), tog("auto", "Automatique", "Automatic", 1.0), tog("son", "Traiter les S", "Treat S", 1.0), tog("con", "Traiter les CH", "Treat SH", 1.0),
    p("fs", "Fréquence S", "S frequency", 3000.0, 14000.0, 6800.0, "Hz", LOG), p("rs", "Réduction S", "S reduction", 0.0, 18.0, 6.0, "dB", LIN), p("fc", "Fréquence CH", "SH frequency", 1500.0, 8000.0, 3500.0, "Hz", LOG), p("rc", "Réduction CH", "SH reduction", 0.0, 18.0, 5.0, "dB", LIN),
    p("sens", "Sensibilité", "Sensitivity", 0.0, 100.0, 50.0, "%", LIN), tog("listen", "Écouter ce qui est retiré", "Listen to what is removed", 0.0), tog("ab", "Son d’origine", "Original sound", 0.0),
    h("sf", 2500.0, 14000.0, 6800.0), h("sw", 0.3, 2.5, 1.1), h("sp1", 0.0, 16000.0, 0.0), h("se1", 0.0, 18.0, 0.0), h("sq1", 1.0, 14.0, 5.0), h("sp2", 0.0, 16000.0, 0.0), h("se2", 0.0, 18.0, 0.0), h("sl", 0.0, 8.0, 0.0),
    h("cf", 1500.0, 9000.0, 3600.0), h("cw", 0.3, 2.5, 1.1), h("cp1", 0.0, 16000.0, 0.0), h("ce1", 0.0, 18.0, 0.0), h("cq1", 1.0, 14.0, 5.0), h("cp2", 0.0, 16000.0, 0.0), h("ce2", 0.0, 18.0, 0.0), h("cl", 0.0, 8.0, 0.0),
    h("lim", -30.0, 30.0, 1.0), h("sep", 1.0, 20.0, 5.0), h("prof", 0.0, 16_000_000.0, 0.0),
] }
const AMT: usize = 0; const AUTO: usize = 1; const SON: usize = 2; const FS: usize = 4; const RS: usize = 5; const FC: usize = 6; const RC: usize = 7; const SENS: usize = 8; const LISTEN: usize = 9; const AB: usize = 10;
const SF: usize = 11; const CF: usize = 19; const LIM: usize = 27; const SEP: usize = 28; const N: usize = 30;
/// Largeur en octaves → Q d'un passe-bande.
pub fn q_oct(w: f32) -> f32 { let k = exp2f(w); k.sqrt() / (k - 1.0) }
#[inline] fn doux(x: f32) -> f32 { let x = x.clamp(0.0, 1.0); x * x * (3.0 - 2.0 * x) }
/// Équilibre visé : niveau d'une consonne sous celui des voyelles, dans sa propre bande, en dB.
const VISE: [f32; 2] = [-9.0, -9.0];
const PAS: usize = 8;
/// Pour reconnaître la consonne, les deux bandes sont écoutées plus étroites qu'elles ne sont corrigées : elles se mélangent moins. Même valeur dans `sibil.ts`.
const SERRE: f32 = 1.8;
pub struct Sibil { v: [f32; N], neuf: bool, sr: f32, grave: [Biquad; 2], det: [Biquad; 2], e: [f32; 3], voix: f32, su: bool, cloche: [Biquad; 6], g: [f32; 6], a: [f32; 6], da: [f32; 6], k: usize, ab: f32, li: f32 }
impl Sibil {
    pub fn new() -> Self { let mut v = [0.0; N]; for (i, q) in reglages().iter().enumerate() { v[i] = q.def; } Self { v, neuf: true, sr: 0.0, grave: Default::default(), det: Default::default(), e: [1e-12; 3], voix: -20.0, su: false, cloche: Default::default(), g: [0.0; 6], a: [0.0; 6], da: [0.0; 6], k: 0, ab: 0.0, li: 0.0 } }
    fn accorde(&mut self, sr: f32) {
        self.neuf = false; self.sr = sr; let v = &self.v; let auto = v[AUTO] > 0.5; let mx = sr * 0.46;
        self.grave[0].set(Bq::Hp, 110.0, 0.7, 0.0, sr); self.grave[1].set(Bq::Lp, 1000.0, 0.7, 0.0, sr);
        for (n, b) in [SF, CF].into_iter().enumerate() {
            let q = q_oct(v[b + 1]); self.det[n].set(Bq::Bp, v[b].min(mx), q * SERRE, 0.0, sr); let f = if auto { v[b] } else { v[if n == 0 { FS } else { FC }] };
            self.cloche[n * 3].set(Bq::Bp, f.min(mx), q.max(0.7), 0.0, sr); for z in 0..2 { let f = v[b + 2 + z * 3]; self.cloche[n * 3 + 1 + z].set(Bq::Bp, if f > 0.0 { f.min(mx) } else { 6000.0 }, v[b + 4].clamp(2.0, 12.0), 0.0, sr); }
        }
    }
    /// Une fois tous les 8 échantillons : quelle consonne, à quel point elle dépasse, et de combien la baisser.
    fn decide(&mut self) {
        let v = &self.v; let auto = v[AUTO] > 0.5; let d10 = |x: f32| 3.0103 * log2f(x.max(1e-12)); let (g, s, c) = (d10(self.e[0]), d10(self.e[1]), d10(self.e[2])); let haut = d10(self.e[1] + self.e[2]);
        let sens = if auto { 0.0 } else { (v[SENS] - 50.0) * 0.12 }; /* une voyelle porte tout le volume de la voix dans le grave : elle est laissée tranquille même quand elle est brillante */ let r = haut - g + sens - if self.su { (g - self.voix + 9.0).max(0.0) * 0.5 } else { 0.0 }; let fr = doux((r + 4.0) / 9.0) * doux((haut + 66.0) / 8.0);
        if fr < 0.15 && g > -58.0 { let t = PAS as f32 / self.sr; if !self.su { self.su = true; self.voix = g; } self.voix += (g - self.voix) * (1.0 - (-t / if g > self.voix { 0.05 } else { 1.6 }).exp()); }
        let ps = doux(0.5 + (s - c - v[LIM]) / (2.2 * v[SEP])); let amt = v[AMT] * 0.02; let mut but = [0f32; 6];
        for n in 0..2 { if v[SON + n] < 0.5 { continue; } let (b, lv) = if n == 0 { (SF, s) } else { (CF, c) }; let part = fr * if n == 0 { ps } else { 1.0 - ps }; if part < 0.01 { continue; }
            // tant qu'aucune voyelle n'a donné le volume de la voix, la consonne est supposée juste un peu forte
            let trop = if self.su { lv - self.voix - VISE[n] + v[b + 7] } else { 3.0 + v[b + 7] } + sens;
            if auto { let large = (0.8 * amt + 0.55 * amt * trop.max(0.0)).min(2.5 + 6.5 * amt); but[n * 3] = -large * part; let p = (0.25 + 0.75 * doux((trop + 2.0) / 9.0)) * part; for z in 0..2 { if v[b + 2 + z * 3] > 0.0 { but[n * 3 + 1 + z] = -(v[b + 3 + z * 3] * 0.45 * amt).min(2.5 + 2.5 * amt) * p; } } }
            else { but[n * 3] = -(1.0 + 0.8 * trop.max(0.0)).min(v[if n == 0 { RS } else { RC }]) * part; }
        }
        let t = PAS as f32 / self.sr; let mo = 1.0 - (-t / 0.0009).exp(); let de = 1.0 - (-t / if fr < 0.3 { 0.009 } else { 0.03 }).exp();
        for q in 0..6 { let k = if but[q] < self.g[q] { mo } else { de }; self.g[q] += (but[q] - self.g[q]) * k; if self.g[q] > -1e-3 { self.g[q] = self.g[q].min(0.0); } self.da[q] = (1.0 - db(self.g[q]) - self.a[q]) / PAS as f32; }
    }
}
impl Fx for Sibil {
    fn set(&mut self, i: usize, v: f32) { if i < N && self.v[i] != v { self.v[i] = v; self.neuf = true; } }
    /// Un export ou un projet rouvert donne toujours le son corrigé, même si l'original était à l'écoute.
    fn ready(&mut self, _: f32) { self.v[AB] = 0.0; self.v[LISTEN] = 0.0; self.ab = 0.0; self.li = 0.0; }
    fn run(&mut self, l: &mut [f32], r: &mut [f32], c: &Ctx) {
        if self.neuf || self.sr != c.sr { self.accorde(c.sr); }
        let kg = 1.0 - coef(4.0, c.sr); let (km, kd) = (1.0 - coef(1.2, c.sr), 1.0 - coef(7.0, c.sr)); let st = 1.0 / (0.008 * c.sr); let (va, vl) = ((self.v[AB] > 0.5) as u8 as f32, (self.v[LISTEN] > 0.5) as u8 as f32);
        for i in 0..l.len() {
            let m = 0.5 * (l[i] + r[i]); let y = self.grave[0].run(m, 0); let g = self.grave[1].run(y, 0); self.e[0] += (g * g - self.e[0]) * kg;
            for n in 0..2 { let x = self.det[n].run(m, 0); let x = x * x; self.e[n + 1] += (x - self.e[n + 1]) * if x > self.e[n + 1] { km } else { kd }; }
            if self.k == 0 { self.decide(); } self.k = (self.k + 1) % PAS;
            for q in 0..6 { self.a[q] += self.da[q]; }
            self.ab += (va - self.ab).clamp(-st, st); self.li += (vl - self.li).clamp(-st, st);
            for (ch, x) in [&mut l[i], &mut r[i]].into_iter().enumerate() { let o = *x; let mut y = o; for q in 0..6 { y -= self.a[q] * self.cloche[q].run(y, ch); } let y = y + (o - y - y) * self.li; *x = y + (o - y) * self.ab; }
        }
        for e in self.e.iter_mut() { if !e.is_finite() { *e = 1e-12; } }
    }
    fn probe(&self) -> [f32; 2] { [self.g[0] + self.g[1].min(self.g[2]), self.g[3] + self.g[4].min(self.g[5])] }
}

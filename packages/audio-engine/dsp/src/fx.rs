//! Tous les effets. Chaque réglage affiché dans l'interface vient du catalogue de ce fichier.
use crate::dsp::*;
use crate::pitch::*;

pub const MAXP: usize = 32;
pub struct Ctx<'a> { pub sr: f32, pub bpm: f32, pub beat: f64, pub playing: bool, pub sc: Option<(&'a [f32], &'a [f32])> }
pub trait Fx {
    fn set(&mut self, i: usize, v: f32);
    fn run(&mut self, l: &mut [f32], r: &mut [f32], c: &Ctx);
    fn lat(&self) -> usize { 0 }
    /// true : l'effet travaille par blocs entiers de 128.
    fn full(&self) -> bool { false }
    /// Voix en direct : l'effet renonce à ce qui demande d'attendre la suite du son.
    fn direct(&mut self) {}
    /// Termine les calculs différés (réponses impulsionnelles) avant un export.
    fn ready(&mut self, _sr: f32) {}
    /// Réduction de gain en dB (compresseurs) ou notes détectée/corrigée (justesse).
    fn probe(&self) -> [f32; 2] { [0.0; 2] }
}
type Bx = Box<dyn Fx>;
#[path = "neo.rs"] mod neo;
#[path = "sibil.rs"] mod sibil;

#[derive(Clone, Copy)]
pub struct P { pub k: &'static str, pub fr: &'static str, pub en: &'static str, pub min: f32, pub max: f32, pub def: f32, pub unit: &'static str, pub t: u8 }
pub struct Def { pub id: &'static str, pub cat: &'static str, pub fr: &'static str, pub en: &'static str, pub mix: f32, pub ps: Vec<P>, pub mk: fn(f32) -> Bx }
const LIN: u8 = 0; const LOG: u8 = 1; const SEL: u8 = 2; const TOG: u8 = 3; const MSK: u8 = 4;
fn p(k: &'static str, fr: &'static str, en: &'static str, min: f32, max: f32, def: f32, unit: &'static str, t: u8) -> P { P { k, fr, en, min, max, def, unit, t } }
fn sel(k: &'static str, fr: &'static str, en: &'static str, opts: &'static str, def: f32) -> P { let n = opts.split('|').count(); P { k, fr, en, min: 0.0, max: (n - 1) as f32, def, unit: opts, t: SEL } }
fn tog(k: &'static str, fr: &'static str, en: &'static str, def: f32) -> P { P { k, fr, en, min: 0.0, max: 1.0, def, unit: "", t: TOG } }

pub const DIVS: &str = "1/1|1/2|1/2T|1/4.|1/4|1/4T|1/8.|1/8|1/8T|1/16.|1/16|1/16T|1/32";
const SYNC: &str = "Libre|1/1|1/2|1/2T|1/4.|1/4|1/4T|1/8.|1/8|1/8T|1/16.|1/16|1/16T|1/32";
const KEYS: &str = "Do|Do♯|Ré|Mi♭|Mi|Fa|Fa♯|Sol|La♭|La|Si♭|Si";
const SCALE_S: &str = "Chromatique|Majeure|Mineure naturelle|Mineure harmonique|Mineure mélodique|Pentatonique majeure|Pentatonique mineure|Blues|Dorien|Phrygien|Lydien|Mixolydien";
pub fn div(i: usize) -> f32 { [4.0, 2.0, 4.0 / 3.0, 1.5, 1.0, 2.0 / 3.0, 0.75, 0.5, 1.0 / 3.0, 0.375, 0.25, 1.0 / 6.0, 0.125][i.min(12)] }

/// Vitesse libre (Hz) ou calée sur le tempo.
#[derive(Default)]
struct Rate { hz: f32, sync: usize, lfo: Lfo }
impl Rate {
    fn new() -> Self { Self { hz: 1.0, ..Default::default() } }
    fn hz(&self, c: &Ctx) -> f32 { if self.sync == 0 { self.hz } else { c.bpm / 60.0 / div(self.sync - 1) } }
    fn begin(&mut self, c: &Ctx) { if self.sync > 0 && c.playing { self.lfo.ph = (c.beat / div(self.sync - 1) as f64).rem_euclid(1.0) as f32; } }
}
fn rate_ps(def: f32, max: f32) -> [P; 2] { [p("rate", "Vitesse", "Rate", 0.02, max, def, "Hz", LOG), sel("sync", "Synchro", "Sync", SYNC, 0.0)] }

// ───────────── Effets à un bouton ─────────────
struct OneKnob { k: u8, parts: Vec<Bx>, wet: f32, dry: [Vec<f32>; 2] }
impl OneKnob {
    fn new(k: u8, sr: f32) -> Self {
        let mut parts: Vec<Bx> = match k {
            0 => vec![mk("eq3", sr), mk("exciter", sr)], 1 => vec![mk("delay_sync", sr)], 2 => vec![mk("transient", sr), mk("comp_digital", sr)],
            3 => vec![mk("rev_room", sr)], 4 => vec![mk("eq3", sr), mk("tape", sr)], 5 => vec![mk("comp_opto", sr), mk("lim_clean", sr)],
            6 => vec![mk("bitcrusher", sr), mk("dist_tube", sr)], _ => vec![mk("tape", sr), mk("eq3", sr)] };
        for (i, id) in Self::ids(k).iter().enumerate() { defaults(id, &mut *parts[i]); }
        Self { k, parts, wet: 1.0, dry: [vec![0.0; BLOCK], vec![0.0; BLOCK]] }
    }
    fn ids(k: u8) -> &'static [&'static str] { match k { 0 => &["eq3", "exciter"], 1 => &["delay_sync"], 2 => &["transient", "comp_digital"], 3 => &["rev_room"], 4 => &["eq3", "tape"], 5 => &["comp_opto", "lim_clean"], 6 => &["bitcrusher", "dist_tube"], _ => &["tape", "eq3"] } }
    fn s(&mut self, i: usize, key: &str, v: f32) { let id = Self::ids(self.k)[i]; if let Some(n) = pidx(id, key) { self.parts[i].set(n, v); } }
}
impl Fx for OneKnob {
    fn set(&mut self, _i: usize, v: f32) {
        let a = (v / 100.0).clamp(0.0, 1.0); self.wet = 1.0;
        match self.k {
            0 => { self.s(0, "high", a * 7.0); self.s(0, "mid", -a * 1.5); self.s(1, "drive", a * 60.0); self.s(1, "amt", a * 45.0); }
            1 => { self.s(0, "fb", 20.0 + a * 45.0); self.wet = a * 0.55; }
            2 => { self.s(0, "att", a * 9.0); self.s(1, "thr", -a * 22.0); self.s(1, "ratio", 1.0 + a * 3.0); self.s(1, "gain", a * 5.0); self.s(1, "att", 18.0); }
            3 => { self.s(0, "decay", 0.3 + a * 1.1); self.wet = a * 0.5; }
            4 => { self.s(0, "low", a * 8.0); self.s(1, "drive", a * 40.0); }
            5 => { self.s(0, "thr", -8.0 - a * 26.0); self.s(0, "ratio", 1.0 + a * 5.0); self.s(0, "gain", a * 12.0); self.s(1, "ceil", -1.0); }
            6 => { self.s(0, "bits", 16.0 - a * 9.0); self.s(0, "rate", 48000.0 * (1.0 - a * 0.8)); self.s(1, "drive", a * 65.0); self.s(1, "level", -a * 4.0); }
            _ => { self.s(0, "drive", a * 60.0); self.s(1, "low", a * 2.5); self.s(1, "high", -a * 3.0); }
        }
    }
    fn run(&mut self, l: &mut [f32], r: &mut [f32], c: &Ctx) {
        let n = l.len(); self.dry[0][..n].copy_from_slice(l); self.dry[1][..n].copy_from_slice(r);
        for q in self.parts.iter_mut() { q.run(l, r, c); }
        if self.wet < 1.0 { for i in 0..n { l[i] = self.dry[0][i] + l[i] * self.wet; r[i] = self.dry[1][i] + r[i] * self.wet; } }
    }
    fn lat(&self) -> usize { self.parts.iter().map(|q| q.lat()).sum() }
}

// ───────────── Nettoyage ─────────────
struct Gate { thr: f32, red: f32, a: f32, h: f32, r: f32, env: Env, hold: f32, g: f32 }
impl Fx for Gate {
    fn set(&mut self, i: usize, v: f32) { match i { 0 => self.thr = v, 1 => self.red = v, 2 => self.a = v, 3 => self.h = v, _ => self.r = v } }
    fn run(&mut self, l: &mut [f32], r: &mut [f32], c: &Ctx) {
        self.env.set(0.5, 15.0, c.sr); let (ca, cr) = (coef(self.a, c.sr), coef(self.r, c.sr)); let th = db(self.thr); let fl = db(-self.red);
        for i in 0..l.len() {
            let k = match c.sc { Some((a, b)) => a[i].abs().max(b[i].abs()), None => l[i].abs().max(r[i].abs()) };
            let e = self.env.run(k);
            if e > th { self.hold = self.h * 0.001 * c.sr; } else if e < th * 0.7 { self.hold -= 1.0; }
            let t = if self.hold > 0.0 { 1.0 } else { fl }; let q = if t > self.g { ca } else { cr };
            self.g = t + q * (self.g - t); l[i] *= self.g; r[i] *= self.g;
        }
    }
    fn probe(&self) -> [f32; 2] { [to_db(self.g), 0.0] }
}
struct DeEss { f: f32, thr: f32, red: f32, listen: bool, bp: [Biquad; 2], env: Env, g: f32 }
impl Fx for DeEss {
    fn set(&mut self, i: usize, v: f32) { match i { 0 => self.f = v, 1 => self.thr = v, 2 => self.red = v, _ => self.listen = v > 0.5 } }
    fn run(&mut self, l: &mut [f32], r: &mut [f32], c: &Ctx) {
        self.bp[0].set(Bq::Hp, self.f, 0.7, 0.0, c.sr); self.bp[1].set(Bq::Lp, (self.f * 2.2).min(18000.0), 0.7, 0.0, c.sr); self.env.set(0.4, 45.0, c.sr);
        for i in 0..l.len() {
            let a = self.bp[0].run(l[i], 0); let b = self.bp[0].run(r[i], 1);
            let a2 = self.bp[1].run(a, 0); let b2 = self.bp[1].run(b, 1);
            let e = to_db(self.env.run(a2.abs().max(b2.abs())));
            self.g = -((e - self.thr).max(0.0) * 0.8).min(self.red); let g = db(self.g);
            if self.listen { l[i] = a2; r[i] = b2; } else { l[i] += a * (g - 1.0); r[i] += b * (g - 1.0); }
        }
    }
    fn probe(&self) -> [f32; 2] { [self.g, 0.0] }
}
struct AntiFb { sens: f32, depth: f32, q: f32, hold: f32, fft: Fft, buf: Vec<f32>, w: usize, c: usize, cnt: Vec<u8>, notch: [(f32, f32, Biquad); 6], re: Vec<f32>, im: Vec<f32>, mag: Vec<f32> }
impl AntiFb { fn new() -> Self { Self { sens: 50.0, depth: 24.0, q: 20.0, hold: 4.0, fft: Fft::new(2048), buf: vec![0.0; 2048], w: 0, c: 0, cnt: vec![0; 1025], notch: [(0.0, 0.0, Biquad::default()); 6], re: vec![0.0; 2048], im: vec![0.0; 2048], mag: vec![0.0; 1025] } }
    fn scan(&mut self, sr: f32) {
        for i in 0..2048 { self.re[i] = self.buf[(self.w + 1 + i) & 2047] * (0.5 - 0.5 * (std::f32::consts::TAU * i as f32 / 2048.0).cos()); self.im[i] = 0.0; }
        self.fft.run(&mut self.re, &mut self.im, false); let mut tot = 0.0;
        for k in 0..1025 { self.mag[k] = self.re[k] * self.re[k] + self.im[k] * self.im[k]; tot += self.mag[k]; }
        let need = db(-6.0 - self.sens * 0.12); // part d'énergie concentrée dans un seul pic
        for n in self.notch.iter_mut() { if n.1 > 0.0 { n.1 -= 1024.0 / sr; } }
        for k in 5..1020 {
            let pk = self.mag[k - 1] + self.mag[k] + self.mag[k + 1];
            let hit = tot > 1e-3 && self.mag[k] >= self.mag[k - 1] && self.mag[k] > self.mag[k + 1] && pk > tot * need && pk > 40.0 * (self.mag[k - 4] + self.mag[k + 4]);
            if hit { self.cnt[k] = self.cnt[k].saturating_add(1); if self.cnt[k] >= 7 {
                let (a, b, cc) = (self.mag[k - 1].sqrt(), self.mag[k].sqrt(), self.mag[k + 1].sqrt()); let f = (k as f32 + (cc - a) / (2.0 * (2.0 * b - a - cc)).max(1e-9)) * sr / 2048.0;
                let j = self.notch.iter().position(|n| n.1 > 0.0 && (n.0 - f).abs() < 40.0).unwrap_or_else(|| { let mut m = 0; for q in 0..6 { if self.notch[q].1 < self.notch[m].1 { m = q; } } m });
                if self.notch[j].1 <= 0.0 { self.notch[j].2.reset(); } self.notch[j].0 = f; self.notch[j].1 = self.hold; } } else { self.cnt[k] = self.cnt[k].saturating_sub(2); }
        }
    } }
impl Fx for AntiFb {
    fn set(&mut self, i: usize, v: f32) { match i { 0 => self.sens = v, 1 => self.depth = v, 2 => self.q = v, _ => self.hold = v } }
    fn run(&mut self, l: &mut [f32], r: &mut [f32], c: &Ctx) {
        for i in 0..l.len() { self.w = (self.w + 1) & 2047; self.buf[self.w] = 0.5 * (l[i] + r[i]); self.c += 1; if self.c >= 1024 { self.c = 0; self.scan(c.sr); } }
        for n in 0..6 { let (f, t, _) = self.notch[n]; if f > 0.0 { let d = -self.depth * (t * 2.0).clamp(0.0, 1.0); self.notch[n].2.set(Bq::Peak, f, self.q, d, c.sr); self.notch[n].2.stereo(l, r); } }
    }
    fn probe(&self) -> [f32; 2] { [self.notch.iter().filter(|n| n.1 > 0.0).count() as f32, 0.0] }
}
struct Denoise { st: [Stft; 2], nf: [Vec<f32>; 2], cur: [Vec<f32>; 2], prv: [Vec<f32>; 2], cnt: [usize; 2], win: [usize; 2], sm: [Vec<f32>; 2], g: [Vec<f32>; 2], red: f32, sens: f32, sp: f32 }
impl Denoise { fn new() -> Self { let z = |v: f32| [vec![v; 513], vec![v; 513]]; Self { st: [Stft::new(1024), Stft::new(1024)], nf: z(0.0), cur: z(1e9), prv: z(1e9), cnt: [0; 2], win: [24; 2], sm: z(0.0), g: z(1.0), red: 18.0, sens: 50.0, sp: 50.0 } } }
impl Fx for Denoise {
    fn set(&mut self, i: usize, v: f32) { match i { 0 => self.red = v, 1 => self.sens = v, _ => self.sp = v } }
    fn run(&mut self, l: &mut [f32], r: &mut [f32], _c: &Ctx) {
        let fl = db(-self.red); let over = 1.6 + self.sens * 0.07; let full = (260.0 - self.sp * 2.1) as usize;
        for ch in 0..2 { let b: &mut [f32] = if ch == 0 { l } else { r }; let (nf, cur, prv, sm, g) = (&mut self.nf[ch], &mut self.cur[ch], &mut self.prv[ch], &mut self.sm[ch], &mut self.g[ch]); let (cnt, win) = (&mut self.cnt[ch], &mut self.win[ch]);
            for x in b.iter_mut() { *x = self.st[ch].run(*x, |re, im| {
                let tot: f32 = re.iter().zip(im.iter()).map(|(a, b)| a * a + b * b).sum(); if tot < 1e-7 { return; } // silence numérique : rien à apprendre
                *cnt += 1; let roll = *cnt >= *win; if roll { *cnt = 0; *win = full; }
                for k in 0..re.len() { let pw = re[k] * re[k] + im[k] * im[k]; sm[k] = if sm[k] == 0.0 { pw } else { 0.85 * sm[k] + 0.15 * pw }; cur[k] = cur[k].min(sm[k]);
                    if roll { let m = cur[k].min(prv[k]) * 2.0; nf[k] = if nf[k] == 0.0 { m } else { 0.5 * nf[k] + 0.5 * m }; prv[k] = cur[k]; cur[k] = sm[k]; }
                    let s = pw.max(sm[k]).max(1e-12); let t = (1.0 - over * nf[k] / s).max(0.0).sqrt().max(fl);
                    g[k] = if t > g[k] { 0.35 * g[k] + 0.65 * t } else { 0.75 * g[k] + 0.25 * t }; }
                for k in 0..re.len() { let a = g[k.saturating_sub(1)]; let c = g[(k + 1).min(re.len() - 1)]; let q = 0.25 * a + 0.5 * g[k] + 0.25 * c; re[k] *= q; im[k] *= q; } }); } }
    }
    fn lat(&self) -> usize { 1024 }
}

// ───────────── Voix ─────────────
struct Tune { det: Detector, ps: Psola, vif: Option<Elastique>, key: i32, scale: usize, speed: f32, force: f32, pres: bool, form: f32, robot: bool, excl: u16, trans: f32, corr: f32, tgt: f32, note: f32, hold: u32, v: bool }
impl Tune { /** En direct, sauf pour une voix transposée ou aux formants changés : là, il faut le traitement complet. */ fn vite(&self) -> bool { self.vif.is_some() && self.trans == 0.0 && self.form == 0.0 }
    fn new(sr: f32) -> Self { Self { det: Detector::new(sr), ps: Psola::new(sr), vif: None, key: 0, scale: 0, speed: 20.0, force: 100.0, pres: true, form: 0.0, robot: false, excl: 0, trans: 0.0, corr: 0.0, tgt: 0.0, note: 0.0, hold: 0, v: false } } }
impl Fx for Tune {
    fn set(&mut self, i: usize, v: f32) { match i { 0 => self.key = v as i32, 1 => self.scale = v as usize, 2 => self.speed = v, 3 => self.force = v, 4 => self.robot = v > 0.5, 5 => self.pres = v > 0.5, 6 => self.form = v, 7 => self.trans = v, _ => self.excl = v as u16 } }
    fn run(&mut self, l: &mut [f32], r: &mut [f32], c: &Ctx) {
        let vite = self.vite(); let hop = c.sr * 0.005; let sp = if self.robot { 0.0 } else { self.speed }; let k = if sp < 1.0 { 0.0 } else { (-hop / (sp * 0.001 * c.sr)).exp() };
        for i in 0..l.len() {
            let x = 0.5 * (l[i] + r[i]);
            if self.det.push(x) {
                self.v = self.det.conf > 0.6 && self.det.level > 0.0008;
                if self.v {
                    self.note = 69.0 + 12.0 * (self.det.f0 / 440.0).log2();
                    let t = snap(self.note, self.key, self.scale, self.excl);
                    if t != self.tgt { if (self.note - self.tgt).abs() > 0.62 || self.hold > 3 || snap(self.tgt, self.key, self.scale, self.excl) != self.tgt { self.tgt = t; self.hold = 0; } else { self.hold += 1; } } else { self.hold = 0; }
                    let mut want = (self.tgt - self.note) * self.force * 0.01;
                    if !self.robot && want.abs() < 0.12 { want *= 0.5; } // le naturel garde les micro-variations
                    self.corr = want + k * (self.corr - want);
                } else { self.corr *= 0.9; }
            }
            let ratio = ((self.corr + self.trans) / 12.0).exp2(); let fm = (self.form / 12.0).exp2() * if self.pres { 1.0 } else { ratio };
            let y = match &mut self.vif { Some(e) if vite => e.run(x, self.det.f0, self.v, ratio), _ => self.ps.run(x, self.det.f0, self.v, ratio, fm) }; l[i] = y; r[i] = y;
        }
    }
    fn lat(&self) -> usize { if self.vite() { 0 } else { self.ps.lat } }
    fn direct(&mut self) { self.vif = Some(Elastique::new(self.det.sr())); }
    fn probe(&self) -> [f32; 2] { if self.v { [self.note, self.note + self.corr] } else { [0.0; 2] } }
}
struct Harmony { det: Detector, ps: [Psola; 3], vif: bool, iv: [i32; 3], lv: [f32; 3], key: i32, scale: usize, form: f32, width: f32, dry: [Delay; 2], rat: [f32; 3], v: bool }
impl Fx for Harmony {
    fn set(&mut self, i: usize, v: f32) { match i { 0 => self.key = v as i32, 1 => self.scale = v as usize, 2 | 4 | 6 => self.iv[(i - 2) / 2] = v.round() as i32, 3 | 5 | 7 => self.lv[(i - 3) / 2] = if v <= -39.5 { 0.0 } else { db(v) }, 8 => self.form = v, _ => self.width = v * 0.01 } }
    fn run(&mut self, l: &mut [f32], r: &mut [f32], _c: &Ctx) {
        let fm = (self.form / 12.0).exp2(); let lat = self.lat(); /* en direct, la voix passe tout de suite et les chœurs suivent */
        for i in 0..l.len() { let x = 0.5 * (l[i] + r[i]);
            if self.det.push(x) { self.v = self.det.conf > 0.6 && self.det.level > 0.0008; if self.v { let n = 69.0 + 12.0 * (self.det.f0 / 440.0).log2(); let b = snap(n, self.key, self.scale, 0) as i32;
                for v in 0..3 { let t = (degree(b, self.iv[v], self.key, self.scale) as f32 - n) / 12.0; self.rat[v] += 0.4 * (t.exp2() - self.rat[v]); } } }
            self.dry[0].push(l[i]); self.dry[1].push(r[i]);
            let (mut a, mut b) = (self.dry[0].at(lat), self.dry[1].at(lat)); let pan = [-1.0, 1.0, 0.0];
            for v in 0..3 { let y = self.ps[v].run(x, self.det.f0, self.v, self.rat[v], fm) * self.lv[v]; let q = pan[v] * self.width; a += y * (1.0 - q.max(0.0)); b += y * (1.0 + q.min(0.0)); }
            l[i] = a; r[i] = b; }
    }
    fn lat(&self) -> usize { if self.vif { 0 } else { self.ps[0].lat } }
    fn direct(&mut self) { self.vif = true; }
}
struct Doubler { d: [Delay; 2], lfo: [Lfo; 2], t: f32, det: f32, wid: f32, lv: f32 }
impl Fx for Doubler {
    fn set(&mut self, i: usize, v: f32) { match i { 0 => self.t = v, 1 => self.det = v, 2 => self.wid = v * 0.01, _ => self.lv = db(v) } }
    fn run(&mut self, l: &mut [f32], r: &mut [f32], c: &Ctx) {
        let dep = self.det * 0.00058 / (std::f32::consts::TAU * 0.7) * c.sr;
        for i in 0..l.len() { self.d[0].push(l[i]); self.d[1].push(r[i]); let b = self.t * 0.001 * c.sr;
            let a = self.d[0].read(b + dep + dep * sin1(self.lfo[0].step(0.7, c.sr))) * self.lv; let q = self.d[1].read(b * 1.37 + dep + dep * sin1(self.lfo[1].step(0.83, c.sr) + 0.4)) * self.lv;
            let w = self.wid; l[i] += a * (0.5 + 0.5 * w) + q * (0.5 - 0.5 * w); r[i] += q * (0.5 + 0.5 * w) + a * (0.5 - 0.5 * w); }
    }
}
struct Voicer { det: Detector, ps: Psola, robot: bool, a: f32, b: f32, mix: f32, v: bool }
impl Fx for Voicer {
    fn set(&mut self, i: usize, v: f32) { match i { 0 => self.a = v, 1 => self.b = v, _ => self.mix = v * 0.01 } }
    fn run(&mut self, l: &mut [f32], r: &mut [f32], _c: &Ctx) {
        for i in 0..l.len() { let x = 0.5 * (l[i] + r[i]); if self.det.push(x) { self.v = self.det.conf > 0.55 && self.det.level > 0.0008; }
            let (rat, fm) = if self.robot { let f = 440.0 * ((self.a - 69.0) / 12.0).exp2(); (lerp(1.0, f / self.det.f0.max(60.0), self.mix), (self.b / 12.0).exp2()) } else { ((self.b / 12.0).exp2(), (self.a / 12.0).exp2()) };
            let y = self.ps.run(x, self.det.f0, self.v, rat, fm); l[i] = y; r[i] = y; }
    }
    fn lat(&self) -> usize { self.ps.lat }
}
struct Phone { lo: f32, hi: f32, dr: f32, noise: f32, f: [Biquad; 4], rng: Rng, env: Env }
impl Fx for Phone {
    fn set(&mut self, i: usize, v: f32) { match i { 0 => self.lo = v, 1 => self.hi = v, 2 => self.dr = v, _ => self.noise = v } }
    fn run(&mut self, l: &mut [f32], r: &mut [f32], c: &Ctx) {
        self.f[0].set(Bq::Hp, self.lo, 0.8, 0.0, c.sr); self.f[1].set(Bq::Hp, self.lo, 0.8, 0.0, c.sr); self.f[2].set(Bq::Lp, self.hi, 0.9, 0.0, c.sr); self.f[3].set(Bq::Lp, self.hi, 0.7, 0.0, c.sr);
        self.env.set(5.0, 200.0, c.sr); let g = db(self.dr * 0.3); let mk = 1.0 / (1.0 + self.dr * 0.02);
        for i in 0..l.len() { let x = 0.5 * (l[i] + r[i]); let e = self.env.run(x.abs()); let mut y = { let t_ = self.f[0].run(x, 0); self.f[1].run(t_, 0) }; y = (y * g).tanh() * mk + self.rng.next() * self.noise * 0.0006 * e.min(0.2) * 5.0;
            y = { let t_ = self.f[2].run(y, 0); self.f[3].run(t_, 0) }; l[i] = y; r[i] = y; }
    }
}
struct Vocal { b: f32, pr: f32, air: f32, cp: f32, f: [Biquad; 4], env: Env, g: f32 }
impl Fx for Vocal {
    fn set(&mut self, i: usize, v: f32) { match i { 0 => self.b = v, 1 => self.pr = v, 2 => self.air = v, _ => self.cp = v } }
    fn run(&mut self, l: &mut [f32], r: &mut [f32], c: &Ctx) {
        let s = c.sr; self.f[0].set(Bq::Hp, 85.0, 0.7, 0.0, s); self.f[1].set(Bq::Peak, 220.0, 0.9, self.b * 0.06, s); self.f[2].set(Bq::Peak, 3600.0, 0.8, self.pr * 0.07, s); self.f[3].set(Bq::HighShelf, 10500.0, 0.7, self.air * 0.09, s);
        for f in self.f.iter_mut() { f.stereo(l, r); } self.env.set(6.0, 120.0, s); let a = self.cp * 0.01;
        for i in 0..l.len() { let e = to_db(self.env.run(l[i].abs().max(r[i].abs()))); self.g = -(e + 30.0 * a + 6.0).max(0.0) * 0.7 * a; let g = db(self.g + a * 8.0); l[i] *= g; r[i] *= g; }
    }
    fn probe(&self) -> [f32; 2] { [self.g, 0.0] }
}

// ───────────── Amplis ─────────────
fn cab_ir(kind: usize, pos: f32, dist: f32, sr: f32) -> Vec<f32> {
    let (lo, res, mud, bite, top) = [(75.0, 110.0, 420.0, 2600.0, 5200.0), (95.0, 140.0, 500.0, 3000.0, 5800.0), (60.0, 95.0, 350.0, 2200.0, 4500.0), (45.0, 70.0, 300.0, 1400.0, 3500.0)][kind.min(3)];
    let mut f = [Biquad::new(Bq::Hp, lo, 0.9, 0.0, sr), Biquad::new(Bq::Peak, res, 1.4, 5.0 - dist * 3.0, sr), Biquad::new(Bq::Peak, mud, 1.0, -4.0, sr), Biquad::new(Bq::Peak, bite, 1.3, 7.0 - pos * 6.0, sr),
        Biquad::new(Bq::Lp, top * (1.0 - pos * 0.45), 0.9, 0.0, sr), Biquad::new(Bq::Lp, top * 1.25 * (1.0 - pos * 0.35), 0.7, 0.0, sr)];
    let mut v: Vec<f32> = (0..1024).map(|i| { let mut x = if i == 0 { 1.0 } else { 0.0 }; for q in f.iter_mut() { x = q.run(x, 0); } x }).collect();
    let src = v.clone(); // premières réflexions du sol et de la pièce
    for (d, g) in [(0.0011 + dist * 0.002, 0.28 * dist), (0.0037 + dist * 0.003, -0.18 * dist), (0.0061, 0.12 * dist)] { let k = (d * sr) as usize; for i in k..1024 { v[i] += src[i - k] * g; } }
    for i in 0..1024 { let t = i as f32 / 1024.0; v[i] *= (1.0 - t * t).max(0.0); } v
}
struct Cab { kind: usize, pos: f32, dist: f32, k2: usize, p2: f32, bl: f32, lv: f32, adv: bool, cv: [Conv; 2], dirty: bool }
impl Cab { fn new(adv: bool, sr: f32) -> Self { let ir = cab_ir(0, 0.2, 0.2, sr); Self { kind: 0, pos: 0.2, dist: 0.2, k2: 1, p2: 0.7, bl: 0.0, lv: 1.0, adv, cv: [Conv::new(&ir), Conv::new(&ir)], dirty: true } } }
impl Fx for Cab {
    fn set(&mut self, i: usize, v: f32) { match i { 0 => self.kind = v as usize, 1 => self.pos = v * 0.01, 2 => self.dist = v * 0.01, 3 => self.lv = db(v), 4 => self.k2 = v as usize, 5 => self.p2 = v * 0.01, _ => self.bl = v * 0.01 } self.dirty |= i != 3; }
    fn run(&mut self, l: &mut [f32], r: &mut [f32], c: &Ctx) {
        if self.dirty { self.dirty = false; let mut a = cab_ir(self.kind, self.pos, self.dist, c.sr); if self.adv { let b = cab_ir(self.k2, self.p2, self.dist, c.sr); for i in 0..1024 { a[i] = lerp(a[i], b[i], self.bl); } }
            for q in 0..2 { let n = Conv::new(&a); self.cv[q].swap_ir(n); } }
        self.cv[0].run(l); self.cv[1].run(r); for x in l.iter_mut().chain(r.iter_mut()) { *x *= self.lv; }
    }
    fn full(&self) -> bool { true }
}
struct Amp { adv: bool, model: usize, v: [f32; 10], pre: [Biquad; 2], tone: [Biquad; 4], post: [Biquad; 2], ov: [Over; 2], sag: Env, dc: [OnePole; 2], cab: Cab, dirty: bool }
impl Amp { fn new(adv: bool, sr: f32) -> Self { Self { adv, model: 0, v: [40.0, 50.0, 50.0, 50.0, 50.0, 0.0, 1.0, 30.0, 40.0, 50.0], pre: Default::default(), tone: Default::default(), post: Default::default(), ov: [Over::new(), Over::new()], sag: Env::default(), dc: Default::default(), cab: Cab::new(false, sr), dirty: true } } }
impl Fx for Amp {
    fn set(&mut self, i: usize, v: f32) { if i == 0 { self.model = v as usize; } else { self.v[i - 1] = v; if i == 7 { self.cab.set(0, (v - 1.0).max(0.0)); } if i == 8 { self.cab.set(1, v); } } self.dirty = true; }
    fn run(&mut self, l: &mut [f32], r: &mut [f32], c: &Ctx) {
        let m = self.model.min(4); let s = c.sr;
        if self.dirty { self.dirty = false; let v = &self.v; let t = |x: f32, g: f32| (x - 50.0) / 50.0 * g;
            self.pre[0].set(Bq::Hp, [60.0, 110.0, 160.0, 120.0, 40.0][m], 0.7, 0.0, s); self.pre[1].set(Bq::Peak, [900.0, 750.0, 850.0, 1100.0, 400.0][m], 0.6, [0.0, 4.0, 7.0, 6.0, 1.0][m], s);
            self.tone[0].set(Bq::LowShelf, 130.0, 0.7, t(v[1], 12.0), s); self.tone[1].set(Bq::Peak, [500.0, 650.0, 700.0, 450.0, 350.0][m], 0.7, t(v[2], 11.0) + [-3.0, 0.0, 1.0, -5.0, 0.0][m], s);
            self.tone[2].set(Bq::HighShelf, 2600.0, 0.7, t(v[3], 12.0), s); self.tone[3].set(Bq::Peak, 4200.0, 0.9, t(v[4], 9.0), s); self.post[0].set(Bq::Hp, 30.0, 0.7, 0.0, s); self.post[1].set(Bq::Lp, 11000.0, 0.7, 0.0, s); for d in self.dc.iter_mut() { d.set(12.0, s); } }
        let dr = self.v[0] * 0.01; let g1 = db([2.0, 10.0, 20.0, 26.0, 4.0][m] + dr * [20.0, 26.0, 30.0, 34.0, 24.0][m]); let vol = db(self.v[5] - [2.0, 6.0, 9.0, 10.0, 4.0][m] - dr * 4.0);
        let (sg, bias) = if self.adv { (self.v[8] * 0.01, (self.v[9] - 50.0) * 0.008) } else { (0.2, 0.12) }; self.sag.set(8.0, 140.0, s); let hard = m >= 2;
        for i in 0..l.len() { let e = self.sag.run(l[i].abs().max(r[i].abs())); let g = g1 / (1.0 + e * sg * 4.0);
            for ch in 0..2 { let b = if ch == 0 { &mut l[i] } else { &mut r[i] }; let x = { let t_ = self.pre[0].run(*b, ch); self.pre[1].run(t_, ch) } * g;
                let y = self.ov[ch].run(x, |x| { let a = ((x + bias) * 0.9).tanh() - (bias * 0.9).tanh(); let q = if hard { (a * 2.2).tanh() } else { a }; q - 0.12 * q * q * q });
                *b = self.dc[ch].hp(y) * vol; } }
        for f in self.tone.iter_mut().chain(self.post.iter_mut()) { f.stereo(l, r); }
        if self.v[6] > 0.5 { // baffle intégré : convolution par blocs de 128
            self.cab.run(l, r, c); }
    }
    fn full(&self) -> bool { true }
    fn lat(&self) -> usize { 8 }
}

// ───────────── Hauteur ─────────────
struct Pv { st: [Stft; 2], ph: [Vec<f32>; 2], sy: [Vec<f32>; 2], semi: f32, cents: f32, form: f32 }
impl Pv { fn new() -> Self { let z = || [vec![0.0; 1025], vec![0.0; 1025]]; Self { st: [Stft::new(2048), Stft::new(2048)], ph: z(), sy: z(), semi: 0.0, cents: 0.0, form: 0.0 } } }
pub fn pv_frame(re: &mut [f32], im: &mut [f32], ph: &mut [f32], sy: &mut [f32], ratio: f32, form: f32, hop: f32) {
    use std::f32::consts::TAU; let n = re.len(); let nf = (n - 1) as f32 * 2.0;
    let mut mag = [0f32; 1025]; let mut frq = [0f32; 1025]; let mut env = [0f32; 1025];
    for k in 0..n { mag[k] = (re[k] * re[k] + im[k] * im[k]).sqrt(); let p = im[k].atan2(re[k]); let w = TAU * k as f32 * hop / nf; let mut d = p - ph[k] - w; d -= TAU * (d / TAU).round(); ph[k] = p; frq[k] = k as f32 + d * nf / (TAU * hop); }
    let w = 14usize; let mut s = 0.0; for k in 0..n + w { if k < n { s += mag[k]; } if k > 2 * w { s -= mag[k - 2 * w - 1]; } if k >= w { env[k - w] = (s / (2 * w + 1) as f32).max(1e-7); } }
    let mut om = [0f32; 1025]; let mut of = [0f32; 1025];
    for k in 0..n { let t = (k as f32 * ratio).round() as usize; if t < n && mag[k] / env[k] > om[t] { om[t] = mag[k] / env[k]; of[t] = frq[k] * ratio; } }
    for k in 0..n { let e = (k as f32 / form).round() as usize; let m = if e < n { om[k] * env[e] } else { 0.0 }; sy[k] = (sy[k] + TAU * of[k] * hop / nf) % TAU; let (s, c) = sy[k].sin_cos(); re[k] = m * c; im[k] = m * s; }
}
impl Fx for Pv {
    fn set(&mut self, i: usize, v: f32) { match i { 0 => self.semi = v, 1 => self.cents = v, _ => self.form = v } }
    fn run(&mut self, l: &mut [f32], r: &mut [f32], _c: &Ctx) {
        let ratio = ((self.semi + self.cents * 0.01) / 12.0).exp2(); let fm = (self.form / 12.0).exp2();
        for ch in 0..2 { let b: &mut [f32] = if ch == 0 { l } else { r }; let (ph, sy) = (&mut self.ph[ch], &mut self.sy[ch]); for x in b.iter_mut() { *x = self.st[ch].run(*x, |re, im| pv_frame(re, im, ph, sy, ratio, fm, 512.0)); } }
    }
    fn lat(&self) -> usize { 2048 }
}
struct Grains { g: [[Grain; 2]; 3], semi: [f32; 3], lv: [f32; 3], pan: [f32; 3], dry: f32, lp: [OnePole; 2], tone: f32 }
impl Grains { fn new(sr: f32, semi: [f32; 3], pan: [f32; 3]) -> Self { let m = || [Grain::new(sr), Grain::new(sr)]; Self { g: [m(), m(), m()], semi, lv: [0.0; 3], pan, dry: 1.0, lp: Default::default(), tone: 12000.0 } }
    fn go(&mut self, l: &mut [f32], r: &mut [f32], sr: f32) { let ra: Vec<f32> = self.semi.iter().map(|s| (s / 12.0).exp2()).collect(); for f in self.lp.iter_mut() { f.set(self.tone, sr); }
        for i in 0..l.len() { let (mut a, mut b) = (0.0, 0.0); for v in 0..3 { if self.lv[v] == 0.0 { continue; } a += self.g[v][0].run(l[i], ra[v]) * self.lv[v] * (1.0 - self.pan[v].max(0.0)); b += self.g[v][1].run(r[i], ra[v]) * self.lv[v] * (1.0 + self.pan[v].min(0.0)); }
            l[i] = l[i] * self.dry + self.lp[0].lp(a); r[i] = r[i] * self.dry + self.lp[1].lp(b); } } }
struct MultiShift(Grains);
impl Fx for MultiShift {
    fn set(&mut self, i: usize, v: f32) { match i { 0 | 3 | 6 => self.0.semi[i / 3] = v, 1 | 4 | 7 => self.0.lv[i / 3] = if v <= -39.5 { 0.0 } else { db(v) }, 2 | 5 | 8 => self.0.pan[i / 3] = v * 0.01, _ => self.0.dry = if v <= -39.5 { 0.0 } else { db(v) } } }
    fn run(&mut self, l: &mut [f32], r: &mut [f32], c: &Ctx) { self.0.go(l, r, c.sr); }
}
struct Octaver(Grains);
impl Fx for Octaver {
    fn set(&mut self, i: usize, v: f32) { match i { 0..=2 => self.0.lv[i] = v * 0.01, 3 => self.0.dry = v * 0.01, _ => self.0.tone = v } }
    fn run(&mut self, l: &mut [f32], r: &mut [f32], c: &Ctx) { self.0.go(l, r, c.sr); }
}

// ───────────── Compression ─────────────
#[inline] fn curve(e: f32, thr: f32, ratio: f32, knee: f32) -> f32 {
    let o = e - thr; let s = 1.0 / ratio.max(1.0) - 1.0;
    if 2.0 * o < -knee { 0.0 } else if 2.0 * o.abs() <= knee && knee > 0.0 { let t = o + knee * 0.5; s * t * t / (2.0 * knee) } else { s * o }
}
struct Comp { kind: u8, thr: f32, ratio: f32, a: f32, r: f32, knee: f32, gain: f32, tone: f32, env: Env, slow: Env, last: f32, g: f32, f: Biquad }
impl Comp { fn new(kind: u8) -> Self { Self { kind, thr: -18.0, ratio: 4.0, a: 10.0, r: 120.0, knee: 6.0, gain: 0.0, tone: 0.0, env: Env::default(), slow: Env::default(), last: 0.0, g: 0.0, f: Biquad::default() } } }
impl Fx for Comp {
    fn set(&mut self, i: usize, v: f32) { match i { 0 => self.thr = v, 1 => self.ratio = v, 2 => self.a = v, 3 => self.r = v, 4 => self.knee = v, 5 => self.gain = v, _ => self.tone = v } }
    fn run(&mut self, l: &mut [f32], r: &mut [f32], c: &Ctx) {
        let s = c.sr; self.env.set(self.a, self.r, s); self.slow.set(self.a * 6.0, self.r * 5.0, s);
        let mkup = db(self.gain); if self.kind == 3 { self.f.set(Bq::HighShelf, 2200.0, 0.6, self.tone, s); }
        for i in 0..l.len() {
            let ext = c.sc.map(|(a, b)| a[i].abs().max(b[i].abs()));
            let x = match (ext, self.kind) { (Some(e), _) => e, (None, 1) => self.last, _ => l[i].abs().max(r[i].abs()) };
            let e = to_db(x); // détection en dB, lissage de la réduction
            let ratio = self.ratio;
            let gr = if self.kind == 1 && ext.is_none() { { let o = e - self.thr; let k = self.knee.max(0.01); let o = if o <= -k * 0.5 { 0.0 } else if o >= k * 0.5 { o } else { (o + k * 0.5).powi(2) / (2.0 * k) }; (o * (ratio - 1.0)).min(40.0) } } else { -curve(e, self.thr, ratio, self.knee) };
            let y = match self.kind { 2 => { let f = self.env.run(gr); let sl = self.slow.run(gr); 0.6 * f + 0.4 * sl } _ => self.env.run(gr) };
            self.g = -y; let g = db(self.g); let (mut a, mut b) = (l[i] * g, r[i] * g); self.last = a.abs().max(b.abs()); a *= mkup; b *= mkup;
            if self.kind == 3 { a = (self.f.run(a, 0) * 1.1).tanh() / 1.1; b = (self.f.run(b, 1) * 1.1).tanh() / 1.1; }
            l[i] = a; r[i] = b;
        }
    }
    fn probe(&self) -> [f32; 2] { [self.g, 0.0] }
}
struct Compander { v: [f32; 7], env: Env, g: f32 }
impl Fx for Compander {
    fn set(&mut self, i: usize, v: f32) { self.v[i.min(6)] = v; }
    fn run(&mut self, l: &mut [f32], r: &mut [f32], c: &Ctx) { let v = self.v; self.env.set(v[2], v[3], c.sr);
        for i in 0..l.len() { let k = c.sc.map(|(a, b)| a[i].abs().max(b[i].abs())).unwrap_or(l[i].abs().max(r[i].abs())); let e = to_db(self.env.run(k)); let dn = curve(e, v[0], v[1], v[4]); let ex = if e < v[5] { ((e - v[5]) * 1.0).max(-40.0) } else { 0.0 }; self.g = dn + ex; let g = db(self.g + v[6]); l[i] *= g; r[i] *= g; } }
    fn probe(&self) -> [f32; 2] { [self.g, 0.0] }
}
struct Multi { n4: bool, f: [f32; 3], thr: [f32; 4], ratio: [f32; 4], gain: [f32; 4], a: f32, r: f32, solo: usize, lp: [[Biquad; 2]; 3], hp: [[Biquad; 2]; 3], ap: [Biquad; 3], env: [Env; 4], g: [f32; 4], dirty: bool }
impl Multi { fn new() -> Self { Self { n4: true, f: [120.0, 800.0, 5000.0], thr: [-20.0; 4], ratio: [3.0; 4], gain: [0.0; 4], a: 10.0, r: 120.0, solo: 0, lp: Default::default(), hp: Default::default(), ap: Default::default(), env: Default::default(), g: [0.0; 4], dirty: true } } }
impl Fx for Multi {
    fn set(&mut self, i: usize, v: f32) { match i { 0 => self.n4 = v > 0.5, 1..=3 => self.f[i - 1] = v, 4 => self.a = v, 5 => self.r = v, 6 => self.solo = v as usize, _ => { let j = i - 7; match j % 3 { 0 => self.thr[j / 3] = v, 1 => self.ratio[j / 3] = v, _ => self.gain[j / 3] = v } } } self.dirty = true; }
    fn run(&mut self, l: &mut [f32], r: &mut [f32], c: &Ctx) {
        let q = 0.7071; if self.dirty { self.dirty = false; let mut f = self.f; f[1] = f[1].max(f[0] * 1.2); f[2] = f[2].max(f[1] * 1.2); for b in 0..3 { for s in 0..2 { self.lp[b][s].set(Bq::Lp, f[b], q, 0.0, c.sr); self.hp[b][s].set(Bq::Hp, f[b], q, 0.0, c.sr); } self.ap[b].set(Bq::Ap, [f[2], f[1], f[2]][b], q, 0.0, c.sr); } for e in self.env.iter_mut() { e.set(self.a, self.r, c.sr); } }
        let last = if self.n4 { 3 } else { 2 };
        for i in 0..l.len() { let mut b = [[0f32; 2]; 4];
            for ch in 0..2 { let x = if ch == 0 { l[i] } else { r[i] }; let mut rest = x;
                for k in 0..last { let lo = { let t_ = self.lp[k][0].run(rest, ch); self.lp[k][1].run(t_, ch) }; let hi = { let t_ = self.hp[k][0].run(rest, ch); self.hp[k][1].run(t_, ch) }; b[k][ch] = lo; rest = hi; }
                b[last][ch] = rest; }
            // Remise en phase des bandes basses par passe-tout, une instance par bande.
            for ch in 0..2 { b[0][ch] = self.ap[1].run(b[0][ch], ch); if last == 3 { b[0][ch] = self.ap[0].run(b[0][ch], ch); b[1][ch] = self.ap[2].run(b[1][ch], ch); } }
            let (mut a, mut d) = (0.0, 0.0);
            for k in 0..=last { let e = to_db(b[k][0].abs().max(b[k][1].abs())); let gr = self.env[k].run(-curve(e, self.thr[k], self.ratio[k], 6.0)); self.g[k] = -gr; let g = db(self.gain[k] - gr); if self.solo == 0 || self.solo == k + 1 { a += b[k][0] * g; d += b[k][1] * g; } }
            l[i] = a; r[i] = d; }
    }
    fn probe(&self) -> [f32; 2] { [self.g.iter().cloned().fold(0.0, f32::min), 0.0] }
}
struct Transient { a: f32, s: f32, o: f32, f: Env, m: Env, sl: Env }
impl Fx for Transient {
    fn set(&mut self, i: usize, v: f32) { match i { 0 => self.a = v, 1 => self.s = v, _ => self.o = v } }
    fn run(&mut self, l: &mut [f32], r: &mut [f32], c: &Ctx) { self.f.set(0.5, 60.0, c.sr); self.m.set(18.0, 60.0, c.sr); self.sl.set(0.5, 450.0, c.sr);
        for i in 0..l.len() { let x = l[i].abs().max(r[i].abs()); let (f, m, s) = (to_db(self.f.run(x) + 1e-5), to_db(self.m.run(x) + 1e-5), to_db(self.sl.run(x) + 1e-5)); let at = ((f - m) / 12.0).clamp(0.0, 1.0); let su = ((s - f) / 18.0).clamp(0.0, 1.0); let g = db(at * self.a + su * self.s + self.o); l[i] *= g; r[i] *= g; } }
}

// ───────────── Limiteurs ─────────────
struct Limit { sr: f32, kind: u8, ceil: f32, inp: f32, rel: f32, look: f32, tp: bool, d: [Delay; 2], win: Vec<f32>, box_: Vec<f32>, sum: f64, i: usize, env: f32, g: f32, n: usize, prev: [f32; 2] }
impl Limit { fn new(kind: u8, sr: f32) -> Self { let m = (sr * 0.011) as usize; Self { sr, kind, ceil: -1.0, inp: 0.0, rel: 80.0, look: if kind == 0 { 3.0 } else { 0.0 }, tp: false, d: [Delay::new(m), Delay::new(m)], win: vec![1.0; m], box_: vec![1.0; m], sum: 0.0, i: 0, env: 1.0, g: 1.0, n: 0, prev: [0.0; 2] } } }
impl Fx for Limit {
    fn set(&mut self, i: usize, v: f32) { match i { 0 => self.ceil = v, 1 => self.inp = v, 2 => self.rel = v, 3 => { self.look = v } _ => self.tp = v > 0.5 } }
    fn run(&mut self, l: &mut [f32], r: &mut [f32], c: &Ctx) {
        let cl = db(self.ceil); let ig = db(self.inp); let n = ((self.look * 0.001 * c.sr) as usize).min(self.win.len() - 1);
        if n != self.n { self.n = n; self.i = 0; self.win.fill(1.0); self.box_.fill(1.0); self.sum = n as f64; }
        let cr = coef(self.rel, c.sr); let k2 = coef(self.rel * 4.0, c.sr);
        for i in 0..l.len() { let (mut a, mut b) = (l[i] * ig, r[i] * ig);
            if self.kind == 2 { a = (a * 0.8).tanh() * 1.25 * 0.9 + a * 0.1; b = (b * 0.8).tanh() * 1.25 * 0.9 + b * 0.1; }
            let mut pk = a.abs().max(b.abs());
            if self.tp { for (q, x) in [(0, a), (1, b)] { let m = 0.5 * (self.prev[q] + x); let s = (x - self.prev[q]).abs() * 0.16; pk = pk.max(m.abs() + s); self.prev[q] = x; } }
            let need = if pk > cl { cl / pk } else { 1.0 };
            let c1 = if self.kind == 2 { lerp(cr, k2, 1.0 - self.env) } else { cr };
            self.env = if need < self.env { need } else { need + c1 * (self.env - need) };
            let mut g = self.env;
            if n > 0 { self.i = (self.i + 1) % n; self.win[self.i] = self.env; let mut m = 1.0f32; for v in &self.win[..n] { m = m.min(*v); } self.sum += (m - self.box_[self.i]) as f64; self.box_[self.i] = m; g = ((self.sum / n as f64) as f32).min(1.0); self.d[0].push(a); self.d[1].push(b); a = self.d[0].at(n); b = self.d[1].at(n); }
            self.g = g; a *= g; b *= g;
            if self.kind == 1 { let sat = |x: f32| { let t = x / cl; (t - t * t * t * 0.09) / 0.91 * cl }; a = sat(a.clamp(-cl, cl)); b = sat(b.clamp(-cl, cl)); }
            l[i] = a.clamp(-cl, cl); r[i] = b.clamp(-cl, cl); }
    }
    fn lat(&self) -> usize { ((self.look * 0.001 * self.sr) as usize).min(self.win.len() - 1) }
    fn probe(&self) -> [f32; 2] { [to_db(self.g), 0.0] }
}

// ───────────── Rythme ─────────────
struct Pump { d: usize, dep: f32, shape: usize, len: f32, src: bool, env: Env, g: f32, ph: f32 }
impl Fx for Pump {
    fn set(&mut self, i: usize, v: f32) { match i { 0 => self.d = v as usize, 1 => self.dep = v * 0.01, 2 => self.shape = v as usize, 3 => self.len = v * 0.01, _ => self.src = v > 0.5 } }
    fn run(&mut self, l: &mut [f32], r: &mut [f32], c: &Ctx) { let dv = div(self.d); let st = c.bpm / 60.0 / c.sr / dv; if c.playing { self.ph = (c.beat / dv as f64).rem_euclid(1.0) as f32; } self.env.set(2.0, 40.0 + 300.0 * self.len, c.sr);
        for i in 0..l.len() { let t = if let (true, Some((a, b))) = (self.src, c.sc) { (self.env.run(a[i].abs().max(b[i].abs())) * 3.0).min(1.0) } else { self.ph += st; if self.ph >= 1.0 { self.ph -= 1.0; } let x = (self.ph / self.len.max(0.05)).min(1.0); match self.shape { 0 => (1.0 - x) * (1.0 - x), 1 => 1.0 - x, 2 => 0.5 + 0.5 * (std::f32::consts::PI * x).cos(), _ => if x < 0.6 { 1.0 } else { (1.0 - x) / 0.4 } } };
            let tg = 1.0 - t * self.dep; self.g += (tg - self.g) * 0.02; l[i] *= self.g; r[i] *= self.g; } }
    fn probe(&self) -> [f32; 2] { [to_db(self.g), 0.0] }
}
struct Gater { d: usize, dep: f32, sm: f32, len: f32, mask: u32, g: f32, pos: f64 }
impl Fx for Gater {
    fn set(&mut self, i: usize, v: f32) { match i { 0 => self.d = v as usize, 1 => self.dep = v * 0.01, 2 => self.sm = v, 3 => self.len = v * 0.01, _ => self.mask = v as u32 } }
    fn run(&mut self, l: &mut [f32], r: &mut [f32], c: &Ctx) { let dv = div(self.d) as f64; if c.playing { self.pos = c.beat / dv; } let st = c.bpm as f64 / 60.0 / c.sr as f64 / dv; let k = coef(self.sm, c.sr);
        for i in 0..l.len() { self.pos += st; let s = self.pos.floor(); let on = self.mask >> (s.rem_euclid(16.0) as u32) & 1 == 1 && ((self.pos - s) as f32) < self.len; let t = if on { 1.0 } else { 1.0 - self.dep }; self.g = t + k * (self.g - t); l[i] *= self.g; r[i] *= self.g; } }
}

// ───────────── EQ ─────────────
struct Eq { mode: u8, v: Vec<f32>, f: Vec<Biquad>, on: Vec<bool>, dirty: bool }
impl Eq { fn new(mode: u8) -> Self { let n = [6, 3, 3, 10][mode as usize]; Self { mode, v: vec![0.0; 24], f: vec![Biquad::default(); n], on: vec![false; n], dirty: true } } }
impl Fx for Eq {
    fn set(&mut self, i: usize, v: f32) { self.v[i] = v; self.dirty = true; }
    fn run(&mut self, l: &mut [f32], r: &mut [f32], c: &Ctx) {
        if self.dirty { self.dirty = false; let v = &self.v; let s = c.sr;
            for b in 0..self.f.len() { let (k, f, g, q) = match self.mode {
                0 => { let j = b * 4; ([Bq::Peak, Bq::LowShelf, Bq::HighShelf, Bq::Hp, Bq::Lp, Bq::Notch, Bq::Bp][(v[j] as usize).saturating_sub(1).min(6)], v[j + 1], v[j + 2], v[j + 3]) }
                1 => ([Bq::LowShelf, Bq::Peak, Bq::HighShelf][b], [v[3], v[4], v[5]][b], v[b], 0.7), 2 => ([Bq::Hp, Bq::HighShelf, Bq::Peak][b], [v[0], 900.0, 12000.0][b], [0.0, v[1], v[2]][b], [0.7, 0.4, 0.6][b]),
                _ => (Bq::Peak, 31.25 * (b as f32).exp2(), v[b], 1.4) };
                self.on[b] = match self.mode { 0 => v[b * 4] > 0.5 && (g != 0.0 || !matches!(k, Bq::Peak | Bq::LowShelf | Bq::HighShelf)), 2 if b == 0 => v[0] > 21.0, _ => g.abs() > 0.01 }; if self.on[b] { self.f[b].set(k, f, q, g, s); } else { self.f[b].reset(); } } }
        for b in 0..self.f.len() { if self.on[b] { self.f[b].stereo(l, r); } }
    }
}
struct MFilter { ty: usize, f: f32, q: f32, slope: bool, dr: f32, lfo: f32, rate: Rate, s: [[Svf; 2]; 2] }
impl Fx for MFilter {
    fn set(&mut self, i: usize, v: f32) { match i { 0 => self.ty = v as usize, 1 => self.f = v, 2 => self.q = v, 3 => self.slope = v > 0.5, 4 => self.dr = v, 5 => self.lfo = v, 6 => self.rate.hz = v, _ => self.rate.sync = v as usize } }
    fn run(&mut self, l: &mut [f32], r: &mut [f32], c: &Ctx) { self.rate.begin(c); let hz = self.rate.hz(c); let g = db(self.dr * 0.24);
        for i in 0..l.len() { let ph = self.rate.lfo.step(hz, c.sr); if i % 8 == 0 { let f = self.f * (self.lfo * 0.03 * sin1(ph)).exp2(); for q in self.s.iter_mut().flatten() { q.set(f, 0.5 + self.q * 0.095, c.sr); } }
            for ch in 0..2 { let x = if ch == 0 { &mut l[i] } else { &mut r[i] }; let mut y = if self.dr > 0.1 { (*x * g).tanh() / g.sqrt() } else { *x }; for s in 0..if self.slope { 2 } else { 1 } { let (lo, bp, hi) = self.s[s][ch].run(y); y = match self.ty { 0 => lo, 1 => hi, 2 => bp, _ => lo + hi }; } *x = y; } } }
}

// ───────────── Délais ─────────────
struct Dly { kind: u8, v: [f32; 10], d: [Delay; 2], t: f32, hp: [OnePole; 2], lp: [OnePole; 2], lfo: Lfo, env: Env }
impl Dly { fn new(kind: u8, sr: f32) -> Self { Self { kind, v: [6.0, 350.0, 35.0, 120.0, 7000.0, 50.0, 0.0, 0.0, 0.0, 0.0], d: [Delay::new((sr * 4.2) as usize), Delay::new((sr * 4.2) as usize)], t: 0.0, hp: Default::default(), lp: Default::default(), lfo: Lfo::default(), env: Env::default() } } }
impl Fx for Dly {
    fn set(&mut self, i: usize, v: f32) { self.v[i] = v; }
    fn run(&mut self, l: &mut [f32], r: &mut [f32], c: &Ctx) {
        let v = self.v; let t = if v[0] < 0.5 { v[1] * 0.001 } else { div(v[0] as usize - 1) * 60.0 / c.bpm }.min(4.0) * c.sr; if self.t == 0.0 { self.t = t; }
        for q in 0..2 { self.hp[q].set(v[3], c.sr); self.lp[q].set(v[4], c.sr); } let fb = v[2] * 0.01; let w = v[5] * 0.01; let pp = self.kind == 2 || v[7] > 0.5; self.env.set(5.0, 250.0, c.sr); let md = v[8] * 0.01 * 0.0025 * c.sr; let dr = 1.0 + v[9] * 0.05;
        for i in 0..l.len() { self.t += (t - self.t) * 0.0006; let m = md * sin1(self.lfo.step(0.6, c.sr)); let a = self.d[0].read(self.t + md + m - 1.0); let b = self.d[1].read(self.t + md - m - 1.0);
            let sat = |x: f32| if dr > 1.01 { (x * dr).tanh() / dr } else { x };
            let fa = sat(self.lp[0].lp(self.hp[0].hp(a))); let fbb = sat(self.lp[1].lp(self.hp[1].hp(b)));
            if pp { self.d[0].push(0.5 * (l[i] + r[i]) + fbb * fb); self.d[1].push(fa * 0.9); } else { self.d[0].push(l[i] + fa * fb); self.d[1].push(r[i] + fbb * fb); }
            let e = self.env.run(l[i].abs().max(r[i].abs())); let g = 1.0 - (v[6] * 0.01) * (e * 5.0).min(1.0); let (x, y) = (fa * g, fbb * g); let mid = 0.5 * (x + y); let s = 0.5 * (x - y) * w * 2.0; let s = if pp { 0.5 * (x - y) * (0.2 + w * 1.6) } else { s }; l[i] = mid + s; r[i] = mid - s; }
    }
}

// ───────────── Modulation ─────────────
/// Paramètres communs : vitesse, synchro, profondeur, feedback, phase stéréo.
struct Mod { kind: u8, rate: Rate, dep: f32, fb: f32, ph: f32, x: f32, y: f32, d: [Delay; 2], s: [Svf; 2], env: Env, ap: [[f32; 12]; 2], last: [f32; 2], g: [f32; 2] }
impl Mod { fn new(kind: u8, sr: f32) -> Self { let n = (sr * 0.06) as usize; Self { kind, rate: Rate::new(), dep: 50.0, fb: 0.0, ph: 90.0, x: 0.0, y: 0.0, d: [Delay::new(n), Delay::new(n)], s: Default::default(), env: Env::default(), ap: [[0.0; 12]; 2], last: [0.0; 2], g: [1.0; 2] } } }
impl Fx for Mod {
    fn set(&mut self, i: usize, v: f32) { match i { 0 => self.rate.hz = v, 1 => self.rate.sync = v as usize, 2 => self.dep = v, 3 => self.fb = v * 0.01, 4 => self.ph = v, 5 => self.x = v, _ => self.y = v } }
    fn run(&mut self, l: &mut [f32], r: &mut [f32], c: &Ctx) {
        self.rate.begin(c); let hz = self.rate.hz(c); let dep = self.dep * 0.01; let off = self.ph / 360.0; let sr = c.sr; let ms = 0.001 * sr; if self.kind == 2 { self.env.set(self.x.max(1.0), self.y.max(5.0), sr); }
        for i in 0..l.len() {
            let ph = self.rate.lfo.step(hz, sr); let inp = [l[i], r[i]]; let mut o = [0.0; 2]; let e = if self.kind == 2 { self.env.run(inp[0].abs().max(inp[1].abs())) } else { 0.0 };
            for ch in 0..2 { let p = ph + off * ch as f32; let s = sin1(p); let x = inp[ch];
                o[ch] = match self.kind {
                    0 => { if i % 8 == 0 { self.s[ch].set(self.x * (dep * 3.0 * s).exp2(), 0.6 + self.fb * 9.0, sr); } let (lo, bp, hi) = self.s[ch].run(x); match self.y as usize { 0 => lo, 1 => bp, _ => hi } }
                    1 => { let sh = lerp(s, (s * 6.0).tanh(), self.x * 0.01); let t = if ch == 0 { 0.5 - 0.5 * sh * dep } else { 0.5 + 0.5 * sin1(ph) * dep }; let t = if ch == 1 { 0.5 + 0.5 * lerp(sin1(ph), (sin1(ph) * 6.0).tanh(), self.x * 0.01) * dep } else { t }; x * (t.clamp(0.0, 1.0) * 2.0).sqrt() }
                    2 => { if i % 8 == 0 { let f = 250.0 * (1.0 + (e * 6.0).min(1.0) * dep * 12.0) * (0.3 * self.rate.hz.min(1.0) * s * 0.3).exp2(); self.s[ch].set(f, 1.0 + self.fb * 9.0, sr); } self.s[ch].run(x).1 * 1.6 }
                    3 => { self.d[ch].push(x + self.last[ch] * self.fb * 0.7); let y = self.d[ch].read((12.0 + 5.0 * dep * s) * ms); self.last[ch] = y; y }
                    4 => { self.d[ch].push(x + self.last[ch] * self.fb * 0.5); let mut y = 0.0; for v in 0..3 { let q = v as f32 / 3.0; y += self.d[ch].read((9.0 + 4.0 * v as f32 + 3.5 * dep * sin1(p * (1.0 + 0.0) + q) + 0.7 * dep * sin1(ph * 1.0 + q * 2.0 + 0.2 * ch as f32)) * ms); } self.last[ch] = y / 3.0; y * 0.55 }
                    5 | 6 => { let n = if self.kind == 5 { 4 } else { 10 }; let f = (if self.kind == 5 { 700.0 } else { 420.0 }) * (dep * 2.4 * s).exp2(); let t = (std::f32::consts::PI * (f / sr).min(0.45)).tan(); let a = (t - 1.0) / (t + 1.0); let mut y = x + self.last[ch] * self.fb * 0.92; for k in 0..n { let z = &mut self.ap[ch][k]; let w = a * y + *z; *z = flush(y - a * w); y = w; } self.last[ch] = flush(y); y }
                    7 => { self.d[ch].push(x + self.last[ch] * self.fb * 0.95); let y = self.d[ch].read((0.4 + (self.x + 0.01) * 0.5 * (1.0 + dep * s)) * ms); self.last[ch] = y; y }
                    8 => { let sh = lerp(s, (s * 8.0).tanh(), self.x * 0.01); let t = 1.0 - dep * (0.5 + 0.5 * sh); self.g[ch] += (t - self.g[ch]) * 0.02; x * self.g[ch] }
                    _ => { self.d[ch].push(x); self.d[ch].read((4.0 + 3.5 * dep * s) * ms) } }; }
            l[i] = o[0]; r[i] = o[1]; }
    }
    fn lat(&self) -> usize { 0 }
}
struct Widener { w: f32, h: f32, lo: f32, d: Delay, f: [OnePole; 1] }
impl Fx for Widener {
    fn set(&mut self, i: usize, v: f32) { match i { 0 => self.w = v * 0.01, 1 => self.h = v, _ => self.lo = v } }
    fn run(&mut self, l: &mut [f32], r: &mut [f32], c: &Ctx) { self.f[0].set(self.lo, c.sr); for i in 0..l.len() { let m = 0.5 * (l[i] + r[i]); let s = 0.5 * (l[i] - r[i]); self.d.push(m); let e = self.d.read(self.h * 0.001 * c.sr); let sd = s * (1.0 + self.w) + e * self.w * 0.45; let sd = self.f[0].hp(sd); l[i] = m + sd; r[i] = m - sd; } }
}

// ───────────── Distorsion et saturation ─────────────
struct Dist { kind: u8, dr: f32, tone: f32, lv: f32, os: bool, x: f32, ov: [Over; 2], pre: [Biquad; 2], post: [Biquad; 2], dc: [OnePole; 2], dirty: bool }
impl Dist { fn new(kind: u8) -> Self { Self { kind, dr: 40.0, tone: 50.0, lv: 0.0, os: true, x: 50.0, ov: [Over::new(), Over::new()], pre: Default::default(), post: Default::default(), dc: Default::default(), dirty: true } } }
#[inline] fn shape(k: u8, x: f32, a: f32) -> f32 { match k {
    0 => { let y = x / (1.0 + x.abs()); y * 1.15 } // blues : doux et symétrique
    1 => { if x >= 0.0 { 1.0 - (-x).exp() } else { -(1.0 - (x * 0.75).exp()) * 1.2 } } // lampe : asymétrique
    2 => { let y = (x * 3.0 + a * 0.5).clamp(-1.0, 1.0); y * 0.85 + 0.15 * (x * 8.0).tanh() - a * 0.35 } // fuzz vintage
    3 => { (x * 5.0).tanh() * (0.8 + 0.2 * (x.abs() * 2.0).min(1.0)) } // fuzz épais
    4 => { let y = (x * 4.0).tanh(); (y * 1.8).clamp(-1.0, 1.0) } // métal
    _ => (x * 1.4).clamp(-1.0, 1.0) - (x * 1.4).clamp(-1.0, 1.0).powi(3) / 3.0 } }
impl Fx for Dist {
    fn set(&mut self, i: usize, v: f32) { match i { 0 => self.dr = v, 1 => self.tone = v, 2 => self.lv = v, 3 => self.os = v > 0.5, _ => self.x = v } self.dirty = true; }
    fn run(&mut self, l: &mut [f32], r: &mut [f32], c: &Ctx) { let k = self.kind as usize;
        if self.dirty { self.dirty = false; self.pre[0].set(Bq::Hp, [220.0, 50.0, 60.0, 40.0, 130.0, 80.0][k], 0.7, 0.0, c.sr); self.pre[1].set(Bq::Peak, [720.0, 500.0, 600.0, 300.0, 900.0, 1000.0][k], 0.7, [6.0, 1.0, 3.0, 2.0, 6.0, 3.0][k], c.sr); let t = self.tone * 0.01; self.post[0].set(Bq::Lp, 900.0 * (t * 4.0).exp2(), 0.7, 0.0, c.sr);
            self.post[1].set(Bq::Peak, [1000.0, 3000.0, 1200.0, 550.0, 650.0, 2000.0][k], 0.8, [0.0, 1.0, 2.0, -9.0 * (self.x * 0.01), -14.0 * (self.x * 0.01), 0.0][k], c.sr); for d in self.dc.iter_mut() { d.set(15.0, c.sr); } }
        let g = db([4.0, 2.0, 10.0, 12.0, 16.0, 8.0][k] + self.dr * [0.3, 0.28, 0.34, 0.34, 0.36, 0.32][k]); let o = db(self.lv - 3.0 - self.dr * 0.07); let a = self.x * 0.01;
        for i in 0..l.len() { for ch in 0..2 { let b = if ch == 0 { &mut l[i] } else { &mut r[i] }; let x = { let t_ = self.pre[0].run(*b, ch); self.pre[1].run(t_, ch) } * g; let kd = self.kind;
            let y = if self.os { self.ov[ch].run(x, |x| shape(kd, x, a)) } else { self.ov[ch].run(x, |x| x) ; shape(kd, x, a) }; *b = self.dc[ch].hp({ let t_ = self.post[0].run(y, ch); self.post[1].run(t_, ch) }) * o; } } }
    fn lat(&self) -> usize { if self.os { 8 } else { 0 } }
}
struct Crush { bits: f32, rate: f32, dit: f32, tone: f32, lofi: bool, hold: [f32; 2], ph: f32, rng: Rng, lp: [Biquad; 2], wow: Lfo, d: [Delay; 2], noise: f32 }
impl Fx for Crush {
    fn set(&mut self, i: usize, v: f32) { match i { 0 => self.bits = v, 1 => self.rate = v, 2 => self.dit = v * 0.01, 3 => self.tone = v, _ => self.noise = v * 0.01 } }
    fn run(&mut self, l: &mut [f32], r: &mut [f32], c: &Ctx) { let q = (self.bits - 1.0).exp2(); let st = (self.rate / c.sr).min(1.0); self.lp[0].set(Bq::Lp, self.tone, 0.7, 0.0, c.sr); self.lp[1].set(Bq::Lp, (self.rate * 0.5).min(self.tone), 0.8, 0.0, c.sr);
        for i in 0..l.len() { let (mut a, mut b) = (l[i], r[i]); if self.lofi { let w = 0.004 * c.sr * (1.0 + self.noise * 0.25 * sin1(self.wow.step(0.9, c.sr))); self.d[0].push(a); self.d[1].push(b); a = self.lp[1].run(self.d[0].read(w), 0); b = self.lp[1].run(self.d[1].read(w), 1); }
            self.ph += st; if self.ph >= 1.0 { self.ph -= 1.0; let n = self.rng.next() * self.dit * 0.5; self.hold = [((a * q + n).round() / q).clamp(-1.0, 1.0), ((b * q + n).round() / q).clamp(-1.0, 1.0)]; } l[i] = self.lp[0].run(self.hold[0], 0); r[i] = self.lp[0].run(self.hold[1], 1); } }
}
struct Exciter { f: f32, dr: f32, amt: f32, hp: Biquad, ov: [Over; 2], d: [Delay; 2] }
impl Fx for Exciter {
    fn set(&mut self, i: usize, v: f32) { match i { 0 => self.f = v, 1 => self.dr = v, _ => self.amt = v * 0.01 } }
    fn run(&mut self, l: &mut [f32], r: &mut [f32], c: &Ctx) { self.hp.set(Bq::Hp, self.f, 0.7, 0.0, c.sr); let g = db(6.0 + self.dr * 0.24); for i in 0..l.len() { for ch in 0..2 { let x = if ch == 0 { &mut l[i] } else { &mut r[i] }; let h = self.hp.run(*x, ch); let y = self.ov[ch].run(h * g, |x| { let t = (x + 0.25).tanh() - 0.245; t }); self.d[ch].push(*x); *x = self.d[ch].at(8) + y / g.sqrt() * self.amt; } } }
    fn lat(&self) -> usize { 8 }
}
struct Tape { dr: f32, wow: f32, age: f32, bump: f32, hiss: f32, ov: [Over; 2], d: [Delay; 2], w: Lfo, f: Lfo, b: Biquad, lp: Biquad, rng: Rng, hp: OnePole }
impl Fx for Tape {
    fn set(&mut self, i: usize, v: f32) { match i { 0 => self.dr = v, 1 => self.wow = v * 0.01, 2 => self.age = v * 0.01, 3 => self.bump = v, _ => self.hiss = v * 0.01 } }
    fn run(&mut self, l: &mut [f32], r: &mut [f32], c: &Ctx) { self.b.set(Bq::Peak, 75.0, 0.9, self.bump, c.sr); self.lp.set(Bq::Lp, 19000.0 - 13500.0 * self.age, 0.6, 0.0, c.sr); self.hp.set(3000.0, c.sr); let g = db(self.dr * 0.18); let mk = 1.0 / (1.0 + self.dr * 0.008); let dep = self.wow * 0.0011 * c.sr;
        for i in 0..l.len() { let t = 56.0 + dep * (sin1(self.w.step(0.55, c.sr)) + 0.2 * sin1(self.f.step(6.3, c.sr))); let n = { let q = self.rng.next(); self.hp.hp(q) * self.hiss * 0.004 };
            for ch in 0..2 { let x = if ch == 0 { &mut l[i] } else { &mut r[i] }; let y = self.ov[ch].run(*x * g, |x| { let y = x * 0.9; y.tanh() / 0.9 }) * mk; self.d[ch].push(y); let y = self.d[ch].read(t + dep * 0.0); *x = self.lp.run(self.b.run(y, ch), ch) + n; } } }
    fn lat(&self) -> usize { 64 }
}

// ───────────── Réverbes ─────────────
struct IrGen { rng: Rng, lp: f32, i: usize, n: usize, kind: usize, sr: f32, tail: f32, early: Vec<(usize, f32)> }
impl IrGen { fn new(kind: usize, dec: f32, seed: u32, sr: f32) -> Self { let mut rng = Rng(seed); let base = [0.011, 0.002, 0.03, 0.006, 0.0015][kind.min(4)]; let early = (0..12).map(|k| (((base * (1.0 + k as f32 * 0.9) * (1.0 + 0.25 * rng.next())) * sr) as usize, 0.8 * 0.82f32.powi(k) * if rng.next() > 0.0 { 1.0 } else { -1.0 })).collect(); Self { rng, lp: 0.0, i: 0, n: ((dec * 1.05).min(2.0) * sr) as usize, kind, sr, tail: dec, early } }
    fn part(&mut self) -> [f32; BLOCK] { let mut o = [0.0; BLOCK]; let k = self.kind.min(4); for x in o.iter_mut() { if self.i < self.n { let t = self.i as f32 / self.sr; let e = (-6.9 * t / self.tail).exp() * (t / [0.02, 0.001, 0.05, 0.01, 0.0005][k]).min(1.0); let cut = [0.35, 0.75, 0.22, 0.5, 0.3][k] * (-t * [1.2, 0.5, 0.7, 1.5, 4.0][k]).exp() + 0.03; self.lp += cut * (self.rng.next() - self.lp); *x = self.lp * e * 0.09 / cut.sqrt().max(0.2); for (d, g) in &self.early { if *d == self.i { *x += g * 0.35; } } } self.i += 1; } o } }
impl Conv { pub fn set_part(&mut self, p: usize, x: &[f32; BLOCK]) { if p >= self.hr.len() { return; } let n = 2 * BLOCK; let (mut re, mut im) = ([0f32; 2 * BLOCK], [0f32; 2 * BLOCK]); re[..BLOCK].copy_from_slice(x); self.fft.run(&mut re[..n], &mut im[..n], false); self.hr[p].copy_from_slice(&re[..BLOCK + 1]); self.hi[p].copy_from_slice(&im[..BLOCK + 1]); }
    pub fn swap_ir(&mut self, n: Conv) { if n.hr.len() == self.hr.len() { self.hr = n.hr; self.hi = n.hi; } }
    pub fn parts(&self) -> usize { self.hr.len() } }
/// kind : 0 pièce, 1 vocale, 2 shimmer, 3 hybride, 4 studio (plaque), 5 convolution, 6 ressorts
struct Rev { ms: [f32; 8], kind: u8, v: [f32; 10], pre: [Delay; 2], dif: Vec<(Delay, usize)>, ln: Vec<Delay>, len: [f32; 8], cur: [f32; 8], g: [f32; 8], lp: [OnePole; 8], lc: [OnePole; 2], hc: [OnePole; 2], lfo: Lfo, env: Env, gr: [Grain; 2], fbk: [f32; 2], cv: Option<[Conv; 2]>, gen: Option<(IrGen, IrGen, usize)>, stamp: u32, ap: [Vec<f32>; 2], dirty: bool, a: Vec<f32>, b: Vec<f32> }
impl Rev { fn new(kind: u8, sr: f32) -> Self {
        let k = sr / 48000.0; let dl = |ms: f32| Delay::new((ms * 0.001 * sr) as usize); let cv = match kind { 5 => Some((sr * 1.6) as usize), 3 => Some((sr * 0.18) as usize), _ => None }.map(|n| [Conv::new(&vec![0.0; n]), Conv::new(&vec![0.0; n])]);
        Self { ms: [0.0; 8], kind, v: [15.0, 1.2, 50.0, 50.0, 120.0, 9000.0, 100.0, 0.0, 30.0, 0.0], pre: [dl(260.0), dl(260.0)], dif: [142, 107, 379, 277, 151, 113, 389, 281].iter().map(|d| { let n = (*d as f32 * k) as usize; (Delay::new(n + 4), n) }).collect(), ln: (0..8).map(|_| dl(320.0)).collect(), len: [1500.0; 8], cur: [1500.0; 8], g: [0.5; 8], lp: Default::default(), lc: Default::default(), hc: Default::default(), lfo: Lfo::default(), env: Env::default(), gr: [Grain::new(sr), Grain::new(sr)], fbk: [0.0; 2], cv, gen: None, stamp: 1, ap: [vec![0.0; 120 * 8], vec![0.0; 120 * 8]], dirty: true, a: vec![0.0; BLOCK], b: vec![0.0; BLOCK] } } }
impl Rev {
    fn regen(&mut self, sr: f32) { self.stamp = 0; let v = &self.v; let (k, d) = if self.kind == 5 { (v[8] as usize, v[1] * (0.6 + v[2] * 0.008)) } else { (0, 0.12) }; self.gen = Some((IrGen::new(k, d, 0x1234567, sr), IrGen::new(k, d, 0x89ABCDE, sr), 0)); }
    fn step_ir(&mut self) -> bool { if let (Some(g), Some(cv)) = (self.gen.as_mut(), self.cv.as_mut()) { if g.2 < cv[0].parts() { let (a, b) = (g.0.part(), g.1.part()); cv[0].set_part(g.2, &a); cv[1].set_part(g.2, &b); g.2 += 1; return true; } } false }
}
impl Fx for Rev {
    fn set(&mut self, i: usize, v: f32) { if self.v[i] != v { self.v[i] = v; self.dirty = true; if self.cv.is_some() && matches!(i, 1 | 2 | 8) { self.stamp = 1; } } }
    fn full(&self) -> bool { self.cv.is_some() }
    fn ready(&mut self, sr: f32) { if self.cv.is_some() { self.regen(sr); while self.step_ir() {} } }
    fn run(&mut self, l: &mut [f32], r: &mut [f32], c: &Ctx) {
        let v = self.v; let sr = c.sr; let n = l.len();
        if self.dirty { self.dirty = false; let sz = 0.25 + v[2] * 0.0125; let base = match self.kind { 0 => [19.3, 23.1, 27.9, 31.7, 36.1, 40.3, 44.9, 50.7], 4 => [11.7, 14.3, 17.1, 21.9, 26.3, 30.1, 33.7, 38.3], 6 => [33.0, 37.1, 41.3, 0.0, 0.0, 0.0, 0.0, 0.0], _ => [37.3, 43.7, 51.1, 59.3, 67.9, 76.3, 86.9, 97.1] };
            for k in 0..8 { self.len[k] = (base[k] * sz * 0.001 * sr).max(32.0); self.g[k] = (10f32).powf(-3.0 * self.len[k] / (sr * v[1].max(0.05))); self.lp[k].set(16000.0 * (-v[3] * 0.035).exp() + 500.0, sr); }
            for q in 0..2 { self.lc[q].set(v[4], sr); self.hc[q].set(v[5], sr); } self.env.set(8.0, 280.0, sr); }
        if self.cv.is_some() { // la réponse est recalculée par petits morceaux, sans bloquer l'audio
            if self.stamp > 0 { self.stamp += 1; if self.stamp > 40 || self.gen.is_none() { self.regen(sr); } }
            for _ in 0..6 { if !self.step_ir() { break; } } }
        let pd = (v[0] * 0.001 * sr) as usize; let w = v[6] * 0.01; let sh = if self.kind == 2 { v[8] * 0.01 * 0.55 } else { 0.0 }; let mut md = [0f32; 8]; let mut ms = self.ms;
        for i in 0..n { let (dl, dr) = (l[i], r[i]); let e = self.env.run(dl.abs().max(dr.abs())); let duck = 1.0 - v[7] * 0.01 * (e * 5.0).min(1.0);
            self.pre[0].push(self.lc[0].hp(dl)); self.pre[1].push(self.lc[1].hp(dr)); let mut x = [self.pre[0].at(pd) + self.fbk[0] * sh, self.pre[1].at(pd) + self.fbk[1] * sh];
            if self.kind == 5 { self.a[i] = x[0]; self.b[i] = x[1]; l[i] = duck; continue; }
            if self.kind == 6 { let mut o = [0.0; 2]; for q in 0..2 { let y = self.ln[q].read(self.len[q]); let mut z = x[q] * 0.6 + self.lp[q].lp(y) * -self.g[q].min(0.92); let a = 0.62; let ap = &mut self.ap[q]; for s in 0..60 { let zz = &mut ap[s * 2..s * 2 + 2]; let d = zz[1]; let y2 = -a * z + d; let nw = z + a * y2; zz[1] = zz[0]; zz[0] = flush(nw); z = y2; } self.ln[q].push(flush(z)); o[q] = z + 0.5 * y; } let m = 0.5 * (o[0] + o[1]); let s = 0.5 * (o[0] - o[1]) * w; l[i] = self.hc[0].lp(m + s) * duck; r[i] = self.hc[1].lp(m - s) * duck; continue; }
            if self.kind == 3 { self.a[i] = x[0]; self.b[i] = x[1]; }
            for q in 0..2 { for s in 0..4 { let (d, n) = &mut self.dif[q * 4 + s]; let z = d.at(*n - 1); let g = if s < 2 { 0.72 } else { 0.6 }; let y = x[q] + g * z; d.push(flush(y)); x[q] = z - g * y; } }
            let ph = self.lfo.step(0.43, sr); if i % 16 == 0 { for k in 0..8 { md[k] = 5.0 * sin1(ph + k as f32 * 0.125); } } let mut o = [0f32; 8]; let mut sum = 0.0;
            for k in 0..8 { self.cur[k] += (self.len[k] - self.cur[k]) * 0.0004; ms[k] += (md[k] - ms[k]) * 0.05; o[k] = self.lp[k].lp(self.ln[k].read(self.cur[k] + ms[k])) * self.g[k]; sum += o[k]; }
            for k in 0..8 { let y = o[k] - sum * 0.25; self.ln[k].push(flush(y + x[k & 1] * 0.5)); }
            let a = o[0] - o[2] + o[4] - o[6] + 0.3 * x[0]; let b = o[1] - o[3] + o[5] - o[7] + 0.3 * x[1];
            if sh > 0.0 { self.fbk = [self.gr[0].run(a * 0.5, 2.0), self.gr[1].run(b * 0.5, 2.0)]; }
            let m = 0.5 * (a + b); let s = 0.5 * (a - b) * w; l[i] = self.hc[0].lp(m + s) * duck; r[i] = self.hc[1].lp(m - s) * duck; }
        self.ms = ms;
        if let Some(cv) = self.cv.as_mut() { if n == BLOCK { cv[0].run(&mut self.a); cv[1].run(&mut self.b); if self.kind == 5 { for i in 0..n { let d = l[i]; let m = 0.5 * (self.a[i] + self.b[i]); let s = 0.5 * (self.a[i] - self.b[i]) * w; l[i] = self.hc[0].lp(m + s) * d; r[i] = self.hc[1].lp(m - s) * d; } } else { let e = v[8] * 0.01; for i in 0..n { l[i] = l[i] * (1.0 - e * 0.6) + self.a[i] * e; r[i] = r[i] * (1.0 - e * 0.6) + self.b[i] * e; } } } }
    }
}

// ───────────── Utilitaires ─────────────
struct Util { g: f32, il: bool, ir: bool, mono: bool, bal: f32 }
impl Fx for Util { fn set(&mut self, i: usize, v: f32) { match i { 0 => self.g = v, 1 => self.il = v > 0.5, 2 => self.ir = v > 0.5, 3 => self.mono = v > 0.5, _ => self.bal = v * 0.01 } }
    fn run(&mut self, l: &mut [f32], r: &mut [f32], _c: &Ctx) { let g = if self.g <= -59.5 { 0.0 } else { db(self.g) }; let (gl, gr) = (g * if self.il { -1.0 } else { 1.0 } * (1.0 - self.bal.max(0.0)), g * if self.ir { -1.0 } else { 1.0 } * (1.0 + self.bal.min(0.0))); for i in 0..l.len() { let (mut a, mut b) = (l[i] * gl, r[i] * gr); if self.mono { a = 0.5 * (a + b); b = a; } l[i] = a; r[i] = b; } } }
struct Width { w: f32, lo: f32, f: OnePole }
impl Fx for Width { fn set(&mut self, i: usize, v: f32) { if i == 0 { self.w = v * 0.01 } else { self.lo = v } }
    fn run(&mut self, l: &mut [f32], r: &mut [f32], c: &Ctx) { self.f.set(self.lo, c.sr); for i in 0..l.len() { let m = 0.5 * (l[i] + r[i]); let mut s = 0.5 * (l[i] - r[i]) * self.w; if self.lo > 21.0 { s = self.f.hp(s); } l[i] = m + s; r[i] = m - s; } } }
/// Micro mono vers stéréo : remet au centre un son présent d'un seul côté, puis l'élargit avec une copie diffuse
/// ajoutée à gauche et retirée à droite. En mono, cette copie s'annule : la voix reste intacte.
struct MonoSt { w: f32, lo: f32, src: usize, mm: f32, mz: f32, e: [Env; 2], g: [f32; 3], hp: [OnePole; 2], lp: OnePole, d: Delay, ap: [Delay; 3] }
impl Fx for MonoSt { fn set(&mut self, i: usize, v: f32) { match i { 0 => self.w = v * 0.01, 1 => self.lo = v, _ => self.src = v as usize } }
    fn run(&mut self, l: &mut [f32], r: &mut [f32], c: &Ctx) {
        for f in &mut self.hp { f.set(self.lo, c.sr); } self.lp.set(9000.0, c.sr); for e in &mut self.e { e.set(0.2, 900.0, c.sr); }
        let k = self.w * 1.1; let nm = 1.0 / (1.0 + 0.5 * k * k).sqrt(); let sl = 1.0 - coef(8.0, c.sr); let bl = 1.0 - coef(90.0, c.sr); let ms = c.sr * 0.001; let len = [(3.1 * ms) as usize, (5.3 * ms) as usize, (8.9 * ms) as usize];
        for i in 0..l.len() { let (a, b) = (l[i], r[i]); let (x, y) = (self.e[0].run(a.abs()), self.e[1].run(b.abs()));
            // Poids de gauche, de droite, et part de stéréo d'origine à garder.
            let t = match self.src { 1 => [0.5, 0.5, 1.0], 2 => [1.0, 0.0, 0.0], 3 => [0.0, 1.0, 0.0], _ => if x.max(y) < 1e-3 { self.g } else if y < x * 0.08 { [1.0, 0.0, 0.0] } else if x < y * 0.08 { [0.0, 1.0, 0.0] } else { [0.5, 0.5, 1.0] } };
            for q in 0..3 { self.g[q] += (t[q] - self.g[q]) * sl; } let m = a * self.g[0] + b * self.g[1]; let s0 = 0.5 * (a - b) * self.g[2];
            self.d.push(m); let mut z = self.d.at((4.0 * ms) as usize); for q in 0..3 { let ap = &mut self.ap[q]; let o = ap.at(len[q] - 1); let y = z + 0.55 * o; ap.push(flush(y)); z = o - 0.55 * y; }
            z = self.hp[0].hp(z); z = self.hp[1].hp(z); z = self.lp.lp(z);
            // Retire de la copie ce qui ressemble à l'original : sinon une note tenue pencherait d'un côté.
            self.mm = flush(self.mm + (m * m - self.mm) * bl); self.mz = flush(self.mz + (m * z - self.mz) * bl); z -= m * (self.mz / (self.mm + 1e-7)).clamp(-1.0, 1.0); let s = s0 + z * k; l[i] = (m + s) * nm; r[i] = (m - s) * nm; } } }
struct Reverse { d: usize, fade: f32, b: [Vec<f32>; 2], w: usize, seg: usize }
impl Fx for Reverse { fn set(&mut self, i: usize, v: f32) { if i == 0 { self.d = v as usize } else { self.fade = v } }
    fn run(&mut self, l: &mut [f32], r: &mut [f32], c: &Ctx) { let n = ((div(self.d) * 60.0 / c.bpm * c.sr) as usize).clamp(256, self.b[0].len() / 2); if n != self.seg { self.seg = n; self.w = 0; } let fd = (self.fade * 0.001 * c.sr).clamp(16.0, n as f32 * 0.5);
        for i in 0..l.len() { let ph = self.w % (2 * n); let k = ph % n; let other = if ph < n { n } else { 0 }; let g = ((k as f32 / fd).min(1.0)).min(((n - 1 - k) as f32 / fd).min(1.0)); self.b[0][ph] = l[i]; self.b[1][ph] = r[i]; l[i] = self.b[0][other + n - 1 - k] * g; r[i] = self.b[1][other + n - 1 - k] * g; self.w = (self.w + 1) % (2 * n); } } }

// ───────────── Catalogue ─────────────
pub fn catalog() -> &'static [Def] { static C: std::sync::OnceLock<Vec<Def>> = std::sync::OnceLock::new(); C.get_or_init(build) }
pub fn find(id: &str) -> Option<usize> { catalog().iter().position(|d| d.id == id) }
fn pidx(id: &str, k: &str) -> Option<usize> { catalog_try(id).and_then(|d| d.iter().position(|q| *q == k)) }
/// Index de réglages utilisés par les effets à un bouton (évite une dépendance circulaire au catalogue).
fn catalog_try(id: &str) -> Option<&'static [&'static str]> { Some(match id { "eq3" => &["low", "mid", "high", "flow", "fmid", "fhigh"], "exciter" => &["freq", "drive", "amt"], "delay_sync" => &["div", "ms", "fb", "lc", "hc", "width", "duck", "pp", "mod", "sat"], "transient" => &["att", "sus", "out"], "comp_digital" | "comp_opto" => &["thr", "ratio", "att", "rel", "knee", "gain"], "rev_room" => &["pre", "decay", "size", "damp", "lc", "hc", "width", "duck"], "tape" => &["drive", "wow", "age", "bump", "hiss"], "lim_clean" => &["ceil", "in", "rel", "look", "tp"], "bitcrusher" => &["bits", "rate", "dith", "tone"], "dist_tube" => &["drive", "tone", "level", "os"], _ => return None }) }
fn defaults(id: &str, f: &mut dyn Fx) { let d: &[f32] = match id { "eq3" => &[0.0, 0.0, 0.0, 110.0, 900.0, 6500.0], "exciter" => &[3500.0, 40.0, 30.0], "delay_sync" => &[8.0, 350.0, 35.0, 200.0, 5000.0, 60.0, 30.0, 0.0, 0.0, 0.0], "transient" => &[0.0, 0.0, 0.0], "comp_digital" | "comp_opto" => &[-18.0, 3.0, 10.0, 120.0, 8.0, 0.0], "rev_room" => &[8.0, 0.8, 40.0, 45.0, 150.0, 9000.0, 100.0, 0.0], "tape" => &[20.0, 0.0, 10.0, 1.0, 0.0], "lim_clean" => &[-1.0, 0.0, 80.0, 2.0, 0.0], "bitcrusher" => &[16.0, 48000.0, 0.0, 18000.0], "dist_tube" => &[20.0, 80.0, 0.0, 1.0], _ => &[] }; for (i, v) in d.iter().enumerate() { f.set(i, *v); } }
pub fn mk(id: &str, sr: f32) -> Bx { match id {
    "eq3" => Box::new(Eq::new(1)), "exciter" => Box::new(Exciter { f: 3500.0, dr: 40.0, amt: 0.3, hp: Biquad::default(), ov: [Over::new(), Over::new()], d: [Delay::new(16), Delay::new(16)] }), "delay_sync" => Box::new(Dly::new(0, sr)), "transient" => Box::new(Transient { a: 0.0, s: 0.0, o: 0.0, f: Env::default(), m: Env::default(), sl: Env::default() }),
    "comp_digital" => Box::new(Comp::new(0)), "comp_opto" => Box::new(Comp::new(2)), "rev_room" => Box::new(Rev::new(0, sr)), "lim_clean" => Box::new(Limit::new(0, sr)), "dist_tube" => Box::new(Dist::new(1)),
    "tape" => Box::new(Tape { dr: 20.0, wow: 0.0, age: 0.1, bump: 1.0, hiss: 0.0, ov: [Over::new(), Over::new()], d: [Delay::new(1024), Delay::new(1024)], w: Lfo::default(), f: Lfo::default(), b: Biquad::default(), lp: Biquad::default(), rng: Rng(7717), hp: OnePole::default() }),
    _ => Box::new(Crush { bits: 12.0, rate: 24000.0, dit: 0.0, tone: 18000.0, lofi: id == "lofi", hold: [0.0; 2], ph: 0.0, rng: Rng(99173), lp: Default::default(), wow: Lfo::default(), d: [Delay::new(4096), Delay::new(4096)], noise: 0.3 }) } }

fn build() -> Vec<Def> {
    let mut v: Vec<Def> = vec![]; let mut add = |id, cat, fr, en, mix: f32, ps: Vec<P>, mk: fn(f32) -> Bx| v.push(Def { id, cat, fr, en, mix, ps, mk });
    let one = |d: f32| vec![p("amt", "Intensité", "Amount", 0.0, 100.0, d, "%", LIN)];
    add("one_shine", "one", "Éclat", "Shine", 100.0, one(45.0), |s| Box::new(OneKnob::new(0, s))); add("one_echo", "one", "Écho", "Echo", 100.0, one(40.0), |s| Box::new(OneKnob::new(1, s)));
    add("one_punch", "one", "Punch", "Punch", 100.0, one(50.0), |s| Box::new(OneKnob::new(2, s))); add("one_room", "one", "Pièce", "Room", 100.0, one(35.0), |s| Box::new(OneKnob::new(3, s)));
    add("one_bass", "one", "Basses", "Bass", 100.0, one(45.0), |s| Box::new(OneKnob::new(4, s))); add("one_level", "one", "Niveleur", "Leveler", 100.0, one(50.0), |s| Box::new(OneKnob::new(5, s)));
    add("one_dirt", "one", "Crasse", "Dirt", 100.0, one(40.0), |s| Box::new(OneKnob::new(6, s))); add("one_warm", "one", "Chaleur", "Warmth", 100.0, one(50.0), |s| Box::new(OneKnob::new(7, s)));

    add("antifb", "clean", "Anti-larsen", "Feedback killer", 100.0, vec![p("sens", "Sensibilité", "Sensitivity", 0.0, 100.0, 50.0, "%", LIN), p("depth", "Profondeur", "Depth", 6.0, 48.0, 24.0, "dB", LIN), p("q", "Finesse", "Notch Q", 5.0, 60.0, 20.0, "", LOG), p("hold", "Maintien", "Hold", 0.5, 20.0, 4.0, "s", LOG)], |_| Box::new(AntiFb::new()));
    add("deesser", "clean", "DeEsser", "De-esser", 100.0, vec![p("freq", "Fréquence", "Frequency", 3000.0, 10000.0, 6000.0, "Hz", LOG), p("thr", "Seuil", "Threshold", -60.0, 0.0, -32.0, "dB", LIN), p("red", "Réduction", "Reduction", 0.0, 24.0, 10.0, "dB", LIN), tog("listen", "Écoute de la bande", "Listen", 0.0)], |_| Box::new(DeEss { f: 6000.0, thr: -32.0, red: 10.0, listen: false, bp: Default::default(), env: Env::default(), g: 0.0 }));
    add("sibil", "clean", "DeEsser sur mesure", "Tailored de-esser", 100.0, sibil::reglages(), |_| Box::new(sibil::Sibil::new()));
    add("gate", "clean", "Noise Gate", "Noise gate", 100.0, vec![p("thr", "Seuil", "Threshold", -80.0, 0.0, -45.0, "dB", LIN), p("red", "Réduction", "Reduction", 0.0, 80.0, 60.0, "dB", LIN), p("att", "Attaque", "Attack", 0.1, 50.0, 1.0, "ms", LOG), p("hold", "Maintien", "Hold", 0.0, 500.0, 60.0, "ms", LIN), p("rel", "Relâchement", "Release", 5.0, 1000.0, 120.0, "ms", LOG)], |_| Box::new(Gate { thr: -45.0, red: 60.0, a: 1.0, h: 60.0, r: 120.0, env: Env::default(), hold: 0.0, g: 0.0 }));
    add("denoise", "clean", "Débruiteur", "Denoiser", 100.0, vec![p("red", "Réduction", "Reduction", 0.0, 40.0, 18.0, "dB", LIN), p("sens", "Sensibilité", "Sensitivity", 0.0, 100.0, 50.0, "%", LIN), p("speed", "Adaptation", "Adaptation", 0.0, 100.0, 50.0, "%", LIN)], |_| Box::new(Denoise::new()));

    add("tune", "voice", "Correction de justesse", "Pitch correction", 100.0, vec![sel("key", "Tonalité", "Key", KEYS, 0.0), sel("scale", "Gamme", "Scale", SCALE_S, 0.0), p("speed", "Vitesse", "Speed", 0.0, 400.0, 20.0, "ms", LIN), p("force", "Force", "Amount", 0.0, 100.0, 100.0, "%", LIN), sel("mode", "Mode", "Mode", "Naturel|Robotique", 0.0), tog("pres", "Préserver les formants", "Preserve formants", 1.0), p("form", "Formants", "Formants", -12.0, 12.0, 0.0, "dt", LIN), p("trans", "Transposition", "Transpose", -12.0, 12.0, 0.0, "dt", LIN), p("excl", "Notes exclues", "Excluded notes", 0.0, 4095.0, 0.0, "12", MSK)], |s| Box::new(Tune::new(s)));
    add("harmony", "voice", "Harmoniseur", "Harmonizer", 100.0, vec![sel("key", "Tonalité", "Key", KEYS, 0.0), sel("scale", "Gamme", "Scale", SCALE_S, 1.0), p("i1", "Voix 1", "Voice 1", -9.0, 9.0, 2.0, "deg", LIN), p("l1", "Niveau 1", "Level 1", -40.0, 6.0, -6.0, "dB", LIN), p("i2", "Voix 2", "Voice 2", -9.0, 9.0, 4.0, "deg", LIN), p("l2", "Niveau 2", "Level 2", -40.0, 6.0, -8.0, "dB", LIN), p("i3", "Voix 3", "Voice 3", -9.0, 9.0, -7.0, "deg", LIN), p("l3", "Niveau 3", "Level 3", -40.0, 6.0, -40.0, "dB", LIN), p("form", "Formants", "Formants", -6.0, 6.0, 0.0, "dt", LIN), p("width", "Largeur", "Width", 0.0, 100.0, 70.0, "%", LIN)],
        |s| Box::new(Harmony { det: Detector::new(s), ps: [Psola::new(s), Psola::new(s), Psola::new(s)], vif: false, iv: [2, 4, -7], lv: [0.5, 0.4, 0.0], key: 0, scale: 1, form: 0.0, width: 0.7, dry: [Delay::new(4096), Delay::new(4096)], rat: [1.0; 3], v: false }));
    add("doubler", "voice", "Doubleur", "Doubler", 100.0, vec![p("time", "Écart", "Time", 5.0, 60.0, 18.0, "ms", LIN), p("detune", "Désaccord", "Detune", 0.0, 40.0, 9.0, "cents", LIN), p("width", "Largeur", "Width", 0.0, 100.0, 100.0, "%", LIN), p("level", "Niveau", "Level", -30.0, 6.0, -5.0, "dB", LIN)], |_| Box::new(Doubler { d: [Delay::new(16384), Delay::new(16384)], lfo: Default::default(), t: 18.0, det: 9.0, wid: 1.0, lv: 0.56 }));
    add("formant", "voice", "Formant", "Formant", 100.0, vec![p("form", "Formants", "Formants", -12.0, 12.0, 4.0, "dt", LIN), p("pitch", "Hauteur", "Pitch", -12.0, 12.0, 0.0, "dt", LIN)], |s| Box::new(Voicer { det: Detector::new(s), ps: Psola::new(s), robot: false, a: 4.0, b: 0.0, mix: 1.0, v: false }));
    add("robot", "voice", "Robot", "Robot", 100.0, vec![p("note", "Note", "Note", 36.0, 72.0, 48.0, "midi", LIN), p("form", "Formants", "Formants", -12.0, 12.0, 0.0, "dt", LIN), p("force", "Force", "Amount", 0.0, 100.0, 100.0, "%", LIN)], |s| Box::new(Voicer { det: Detector::new(s), ps: Psola::new(s), robot: true, a: 48.0, b: 0.0, mix: 1.0, v: false }));
    add("phone", "voice", "Téléphone", "Telephone", 100.0, vec![p("lo", "Coupe-bas", "Low cut", 150.0, 1000.0, 400.0, "Hz", LOG), p("hi", "Coupe-haut", "High cut", 1500.0, 8000.0, 3200.0, "Hz", LOG), p("drive", "Drive", "Drive", 0.0, 100.0, 35.0, "%", LIN), p("noise", "Grésillement", "Noise", 0.0, 100.0, 15.0, "%", LIN)], |_| Box::new(Phone { lo: 400.0, hi: 3200.0, dr: 35.0, noise: 15.0, f: Default::default(), rng: Rng(4242), env: Env::default() }));
    add("vocal", "voice", "Rehausseur vocal", "Vocal enhancer", 100.0, vec![p("body", "Corps", "Body", -100.0, 100.0, 0.0, "%", LIN), p("pres", "Présence", "Presence", 0.0, 100.0, 45.0, "%", LIN), p("air", "Air", "Air", 0.0, 100.0, 40.0, "%", LIN), p("comp", "Densité", "Density", 0.0, 100.0, 40.0, "%", LIN)], |_| Box::new(Vocal { b: 0.0, pr: 45.0, air: 40.0, cp: 40.0, f: Default::default(), env: Env::default(), g: 0.0 }));

    const CABS: &str = "4x12 fermé|1x12 ouvert|2x12 sombre|Basse 1x15"; const MODELS: &str = "Clair|Crunch|Lead|Moderne|Basse";
    let amp = || vec![sel("model", "Modèle", "Model", MODELS, 1.0), p("drive", "Drive", "Drive", 0.0, 100.0, 40.0, "%", LIN), p("bass", "Graves", "Bass", 0.0, 100.0, 50.0, "%", LIN), p("mid", "Médiums", "Mids", 0.0, 100.0, 50.0, "%", LIN), p("treb", "Aigus", "Treble", 0.0, 100.0, 50.0, "%", LIN), p("pres", "Présence", "Presence", 0.0, 100.0, 50.0, "%", LIN), p("vol", "Volume", "Volume", -30.0, 12.0, 0.0, "dB", LIN), sel("cab", "Baffle", "Cabinet", "Aucun|4x12 fermé|1x12 ouvert|2x12 sombre|Basse 1x15", 1.0), p("mic", "Position", "Mic position", 0.0, 100.0, 30.0, "%", LIN)];
    add("amp", "amp", "Ampli guitare", "Guitar amp", 100.0, amp(), |s| Box::new(Amp::new(false, s)));
    add("cab", "amp", "Baffle", "Cabinet", 100.0, vec![sel("cab", "Baffle", "Cabinet", CABS, 0.0), p("mic", "Position", "Mic position", 0.0, 100.0, 20.0, "%", LIN), p("dist", "Distance", "Distance", 0.0, 100.0, 20.0, "%", LIN), p("level", "Niveau", "Level", -24.0, 12.0, 0.0, "dB", LIN)], |s| Box::new(Cab::new(false, s)));
    let mut a2 = amp(); a2.push(p("sag", "Affaissement", "Sag", 0.0, 100.0, 40.0, "%", LIN)); a2.push(p("bias", "Polarisation", "Bias", 0.0, 100.0, 50.0, "%", LIN)); add("amp_pro", "amp", "Ampli avancé", "Advanced amp", 100.0, a2, |s| Box::new(Amp::new(true, s)));
    add("cab_pro", "amp", "Baffle avancé", "Advanced cabinet", 100.0, vec![sel("cab", "Baffle A", "Cabinet A", CABS, 0.0), p("mic", "Micro A", "Mic A", 0.0, 100.0, 20.0, "%", LIN), p("dist", "Distance", "Distance", 0.0, 100.0, 25.0, "%", LIN), p("level", "Niveau", "Level", -24.0, 12.0, 0.0, "dB", LIN), sel("cab2", "Baffle B", "Cabinet B", CABS, 1.0), p("mic2", "Micro B", "Mic B", 0.0, 100.0, 70.0, "%", LIN), p("blend", "Mélange A/B", "Blend A/B", 0.0, 100.0, 40.0, "%", LIN)], |s| Box::new(Cab::new(true, s)));

    add("pitch", "pitch", "Pitch Shifter", "Pitch shifter", 100.0, vec![p("semi", "Demi-tons", "Semitones", -24.0, 24.0, 0.0, "dt", LIN), p("cents", "Cents", "Cents", -100.0, 100.0, 0.0, "cents", LIN), p("form", "Formants", "Formants", -12.0, 12.0, 0.0, "dt", LIN)], |_| Box::new(Pv::new()));
    add("multipitch", "pitch", "Multi Shifter", "Multi shifter", 100.0, vec![p("s1", "Voix 1", "Voice 1", -24.0, 24.0, 7.0, "dt", LIN), p("l1", "Niveau 1", "Level 1", -40.0, 6.0, -8.0, "dB", LIN), p("p1", "Pan 1", "Pan 1", -100.0, 100.0, -60.0, "%", LIN), p("s2", "Voix 2", "Voice 2", -24.0, 24.0, 12.0, "dt", LIN), p("l2", "Niveau 2", "Level 2", -40.0, 6.0, -10.0, "dB", LIN), p("p2", "Pan 2", "Pan 2", -100.0, 100.0, 60.0, "%", LIN), p("s3", "Voix 3", "Voice 3", -24.0, 24.0, -12.0, "dt", LIN), p("l3", "Niveau 3", "Level 3", -40.0, 6.0, -40.0, "dB", LIN), p("p3", "Pan 3", "Pan 3", -100.0, 100.0, 0.0, "%", LIN), p("dry", "Son direct", "Dry", -40.0, 6.0, 0.0, "dB", LIN)], |s| Box::new(MultiShift(Grains::new(s, [7.0, 12.0, -12.0], [-0.6, 0.6, 0.0]))));
    add("octaver", "pitch", "Double octaveur", "Dual octaver", 100.0, vec![p("o1", "Octave -1", "Octave -1", 0.0, 100.0, 60.0, "%", LIN), p("o2", "Octave -2", "Octave -2", 0.0, 100.0, 20.0, "%", LIN), p("up", "Octave +1", "Octave +1", 0.0, 100.0, 0.0, "%", LIN), p("dry", "Son direct", "Dry", 0.0, 100.0, 80.0, "%", LIN), p("tone", "Tonalité", "Tone", 200.0, 12000.0, 3000.0, "Hz", LOG)], |s| Box::new(Octaver(Grains::new(s, [-12.0, -24.0, 12.0], [0.0; 3]))));

    let cmp = |th: f32, ra: f32, a: f32, r: f32, k: f32| vec![p("thr", "Seuil", "Threshold", -60.0, 0.0, th, "dB", LIN), p("ratio", "Ratio", "Ratio", 1.0, 20.0, ra, ":1", LOG), p("att", "Attaque", "Attack", 0.1, 200.0, a, "ms", LOG), p("rel", "Relâchement", "Release", 10.0, 2000.0, r, "ms", LOG), p("knee", "Knee", "Knee", 0.0, 24.0, k, "dB", LIN), p("gain", "Gain", "Makeup", -12.0, 24.0, 3.0, "dB", LIN)];
    let mut mb = vec![sel("bands", "Bandes", "Bands", "3 bandes|4 bandes", 1.0), p("f1", "Coupure 1", "Split 1", 40.0, 500.0, 120.0, "Hz", LOG), p("f2", "Coupure 2", "Split 2", 300.0, 4000.0, 800.0, "Hz", LOG), p("f3", "Coupure 3", "Split 3", 2000.0, 14000.0, 5000.0, "Hz", LOG), p("att", "Attaque", "Attack", 0.5, 200.0, 12.0, "ms", LOG), p("rel", "Relâchement", "Release", 10.0, 1500.0, 140.0, "ms", LOG), sel("solo", "Solo", "Solo", "Aucun|Bande 1|Bande 2|Bande 3|Bande 4", 0.0)];
    for (a, b, c, d, e, f, g, h, i) in [("t1", "Seuil 1", "Thresh 1", "r1", "Ratio 1", "Ratio 1", "g1", "Gain 1", "Gain 1"), ("t2", "Seuil 2", "Thresh 2", "r2", "Ratio 2", "Ratio 2", "g2", "Gain 2", "Gain 2"), ("t3", "Seuil 3", "Thresh 3", "r3", "Ratio 3", "Ratio 3", "g3", "Gain 3", "Gain 3"), ("t4", "Seuil 4", "Thresh 4", "r4", "Ratio 4", "Ratio 4", "g4", "Gain 4", "Gain 4")] { mb.push(p(a, b, c, -60.0, 0.0, -20.0, "dB", LIN)); mb.push(p(d, e, f, 1.0, 20.0, 2.5, ":1", LOG)); mb.push(p(g, h, i, -12.0, 12.0, 0.0, "dB", LIN)); }
    add("multiband", "comp", "Multibande", "Multiband", 100.0, mb, |_| Box::new(Multi::new()));
    add("compander", "comp", "Compander", "Compander", 100.0, vec![p("thr", "Seuil", "Threshold", -60.0, 0.0, -20.0, "dB", LIN), p("ratio", "Ratio", "Ratio", 1.0, 20.0, 3.0, ":1", LOG), p("att", "Attaque", "Attack", 0.1, 200.0, 5.0, "ms", LOG), p("rel", "Relâchement", "Release", 10.0, 2000.0, 120.0, "ms", LOG), p("knee", "Knee", "Knee", 0.0, 24.0, 6.0, "dB", LIN), p("exp", "Expansion", "Expander threshold", -80.0, -10.0, -50.0, "dB", LIN), p("gain", "Gain", "Makeup", -12.0, 24.0, 3.0, "dB", LIN)], |_| Box::new(Compander { v: [-20.0, 3.0, 5.0, 120.0, 6.0, -50.0, 3.0], env: Env::default(), g: 0.0 }));
    add("comp_digital", "comp", "Compresseur numérique", "Digital compressor", 100.0, cmp(-18.0, 4.0, 5.0, 100.0, 4.0), |s| mk("comp_digital", s)); add("comp_fb", "comp", "Compresseur à rétroaction", "Feedback compressor", 100.0, cmp(-20.0, 3.0, 10.0, 150.0, 6.0), |_| Box::new(Comp::new(1)));
    add("comp_opto", "comp", "Compresseur optique", "Optical compressor", 100.0, cmp(-22.0, 3.5, 15.0, 200.0, 12.0), |s| mk("comp_opto", s));
    let mut pd = cmp(-28.0, 6.0, 8.0, 250.0, 6.0); pd.push(p("tone", "Tonalité", "Tone", -12.0, 12.0, 0.0, "dB", LIN)); add("comp_pedal", "comp", "Compresseur pédale", "Pedal compressor", 100.0, pd, |_| Box::new(Comp::new(3)));
    add("transient", "comp", "Façonneur de transitoires", "Transient shaper", 100.0, vec![p("att", "Attaque", "Attack", -15.0, 15.0, 4.0, "dB", LIN), p("sus", "Tenue", "Sustain", -15.0, 15.0, 0.0, "dB", LIN), p("out", "Sortie", "Output", -12.0, 12.0, 0.0, "dB", LIN)], |s| mk("transient", s));

    let lim = |lk: f32, r: f32| vec![p("ceil", "Plafond", "Ceiling", -12.0, 0.0, -1.0, "dB", LIN), p("in", "Gain d'entrée", "Input gain", 0.0, 24.0, 3.0, "dB", LIN), p("rel", "Relâchement", "Release", 5.0, 1000.0, r, "ms", LOG), P { t: 5, ..p("look", "Anticipation", "Lookahead", 0.0, 10.0, lk, "ms", LIN) }, tog("tp", "True peak", "True peak", 1.0)];
    add("lim_clean", "limit", "Limiteur transparent", "Clean limiter", 100.0, lim(3.0, 80.0), |s| mk("lim_clean", s)); add("lim_fet", "limit", "Limiteur FET", "FET limiter", 100.0, lim(0.0, 60.0), |s| Box::new(Limit::new(1, s))); add("lim_vintage", "limit", "Limiteur vintage", "Vintage limiter", 100.0, lim(1.0, 220.0), |s| Box::new(Limit::new(2, s)));

    add("pump", "rhythm", "Pompage sidechain", "Sidechain pump", 100.0, vec![sel("div", "Division", "Division", DIVS, 4.0), p("depth", "Profondeur", "Depth", 0.0, 100.0, 75.0, "%", LIN), sel("shape", "Forme", "Shape", "Courbe|Linéaire|Sinus|Palier", 0.0), p("len", "Durée", "Length", 10.0, 100.0, 80.0, "%", LIN), tog("src", "Suivre la piste sidechain", "Follow sidechain track", 0.0)], |_| Box::new(Pump { d: 4, dep: 0.75, shape: 0, len: 0.8, src: false, env: Env::default(), g: 1.0, ph: 0.0 }));
    add("gater", "rhythm", "Gater", "Gater", 100.0, vec![sel("div", "Division", "Division", DIVS, 10.0), p("depth", "Profondeur", "Depth", 0.0, 100.0, 100.0, "%", LIN), p("smooth", "Lissage", "Smoothing", 0.5, 40.0, 3.0, "ms", LOG), p("len", "Durée du pas", "Step length", 10.0, 100.0, 70.0, "%", LIN), p("steps", "Motif de pas", "Step pattern", 0.0, 65535.0, 46811.0, "16", MSK)], |_| Box::new(Gater { d: 10, dep: 1.0, sm: 3.0, len: 0.7, mask: 46811, g: 1.0, pos: 0.0 }));

    const TY: &str = "Off|Cloche|Plateau grave|Plateau aigu|Coupe-bas|Coupe-haut|Encoche|Passe-bande"; let mut eq = vec![];
    for (a, b, c, d, e, f, g, h, i, t, fr) in [("t1", "Type 1", "f1", "Fréq 1", "g1", "Gain 1", "q1", "Q 1", 0, 4.0, 40.0), ("t2", "Type 2", "f2", "Fréq 2", "g2", "Gain 2", "q2", "Q 2", 0, 2.0, 120.0), ("t3", "Type 3", "f3", "Fréq 3", "g3", "Gain 3", "q3", "Q 3", 0, 1.0, 400.0), ("t4", "Type 4", "f4", "Fréq 4", "g4", "Gain 4", "q4", "Q 4", 0, 1.0, 1500.0), ("t5", "Type 5", "f5", "Fréq 5", "g5", "Gain 5", "q5", "Q 5", 0, 1.0, 4000.0), ("t6", "Type 6", "f6", "Fréq 6", "g6", "Gain 6", "q6", "Q 6", 0, 3.0, 10000.0)] { let _ = i; eq.push(sel(a, b, b, TY, t)); eq.push(p(c, d, d, 20.0, 20000.0, fr, "Hz", LOG)); eq.push(p(e, f, f, -24.0, 24.0, 0.0, "dB", LIN)); eq.push(p(g, h, h, 0.1, 18.0, 0.8, "", LOG)); }
    add("eq_visual", "eq", "EQ visuel", "Visual EQ", 100.0, eq, |_| Box::new(Eq::new(0)));
    add("eq3", "eq", "EQ 3 bandes", "3-band EQ", 100.0, vec![p("low", "Graves", "Low", -18.0, 18.0, 0.0, "dB", LIN), p("mid", "Médiums", "Mid", -18.0, 18.0, 0.0, "dB", LIN), p("high", "Aigus", "High", -18.0, 18.0, 0.0, "dB", LIN), p("flow", "Fréq. graves", "Low freq", 40.0, 400.0, 110.0, "Hz", LOG), p("fmid", "Fréq. médiums", "Mid freq", 200.0, 5000.0, 900.0, "Hz", LOG), p("fhigh", "Fréq. aigus", "High freq", 2000.0, 14000.0, 6500.0, "Hz", LOG)], |s| mk("eq3", s));
    add("eq_simple", "eq", "EQ simple", "Simple EQ", 100.0, vec![p("lc", "Coupe-bas", "Low cut", 20.0, 500.0, 20.0, "Hz", LOG), p("tilt", "Bascule", "Tilt", -12.0, 12.0, 0.0, "dB", LIN), p("air", "Air", "Air", -12.0, 12.0, 0.0, "dB", LIN)], |_| Box::new(Eq::new(2)));
    add("eq_graphic", "eq", "EQ graphique", "Graphic EQ", 100.0, [("b1", "31 Hz"), ("b2", "62 Hz"), ("b3", "125 Hz"), ("b4", "250 Hz"), ("b5", "500 Hz"), ("b6", "1 kHz"), ("b7", "2 kHz"), ("b8", "4 kHz"), ("b9", "8 kHz"), ("b10", "16 kHz")].iter().map(|(k, n)| p(k, n, n, -15.0, 15.0, 0.0, "dB", LIN)).collect(), |_| Box::new(Eq::new(3)));
    add("multifilter", "eq", "Multi-filtre", "Multi filter", 100.0, vec![sel("type", "Type", "Type", "Passe-bas|Passe-haut|Passe-bande|Encoche", 0.0), p("freq", "Fréquence", "Frequency", 20.0, 20000.0, 2000.0, "Hz", LOG), p("res", "Résonance", "Resonance", 0.0, 100.0, 20.0, "%", LIN), sel("slope", "Pente", "Slope", "12 dB|24 dB", 1.0), p("drive", "Drive", "Drive", 0.0, 100.0, 0.0, "%", LIN), p("lfo", "Modulation", "LFO depth", 0.0, 100.0, 0.0, "%", LIN), p("rate", "Vitesse", "Rate", 0.02, 20.0, 0.5, "Hz", LOG), sel("sync", "Synchro", "Sync", SYNC, 0.0)], |_| Box::new(MFilter { ty: 0, f: 2000.0, q: 20.0, slope: true, dr: 0.0, lfo: 0.0, rate: Rate::new(), s: Default::default() }));

    let dl = |d: f32, fb: f32, lc: f32, hc: f32, w: f32, pp: f32, m: f32, st: f32| vec![sel("div", "Temps", "Time", "Libre|1/1|1/2|1/2T|1/4.|1/4|1/4T|1/8.|1/8|1/8T|1/16.|1/16|1/16T|1/32", d), p("ms", "Temps libre", "Free time", 1.0, 2000.0, 350.0, "ms", LOG), p("fb", "Feedback", "Feedback", 0.0, 95.0, fb, "%", LIN), p("lc", "Coupe-bas", "Low cut", 20.0, 2000.0, lc, "Hz", LOG), p("hc", "Coupe-haut", "High cut", 500.0, 18000.0, hc, "Hz", LOG), p("width", "Largeur", "Width", 0.0, 100.0, w, "%", LIN), p("duck", "Ducking", "Ducking", 0.0, 100.0, 0.0, "%", LIN), tog("pp", "Ping-pong", "Ping-pong", pp), p("mod", "Modulation", "Modulation", 0.0, 100.0, m, "%", LIN), p("sat", "Saturation", "Saturation", 0.0, 100.0, st, "%", LIN)];
    add("delay_sync", "delay", "Délai synchronisé", "Synced delay", 25.0, dl(8.0, 35.0, 120.0, 9000.0, 50.0, 0.0, 0.0, 0.0), |s| mk("delay_sync", s)); add("delay_filter", "delay", "Écho filtré", "Filtered echo", 28.0, dl(7.0, 50.0, 400.0, 2600.0, 50.0, 0.0, 25.0, 35.0), |s| Box::new(Dly::new(1, s))); add("delay_pp", "delay", "Ping-pong", "Ping-pong", 28.0, dl(8.0, 45.0, 150.0, 7000.0, 100.0, 1.0, 0.0, 0.0).into_iter().filter(|q| q.k != "pp").collect(), |s| Box::new(Skip(Dly::new(2, s), &[0, 1, 2, 3, 4, 5, 6, 8, 9])));

    let md = |r: f32, d: f32, fb: f32, ph: f32, ex: Vec<P>| { let mut v = rate_ps(r, 20.0).to_vec(); v.push(p("depth", "Profondeur", "Depth", 0.0, 100.0, d, "%", LIN)); v.push(p("fb", "Feedback", "Feedback", 0.0, 100.0, fb, "%", LIN)); v.push(p("phase", "Phase stéréo", "Stereo phase", 0.0, 180.0, ph, "°", LIN)); v.extend(ex); v };
    add("autofilter", "mod", "Filtre auto", "Auto filter", 100.0, md(0.5, 50.0, 30.0, 0.0, vec![p("freq", "Fréquence", "Frequency", 80.0, 8000.0, 900.0, "Hz", LOG), sel("type", "Type", "Type", "Passe-bas|Passe-bande|Passe-haut", 0.0)]), |s| Box::new(Mod::new(0, s)));
    let nofb = |v: Vec<P>| v; let _ = nofb;
    add("autopan", "mod", "Auto-pan", "Auto pan", 100.0, md(1.0, 70.0, 0.0, 180.0, vec![p("shape", "Forme carrée", "Squareness", 0.0, 100.0, 0.0, "%", LIN)]).into_iter().filter(|q| q.k != "fb" && q.k != "phase").collect(), |s| Box::new(Skip(Mod::new(1, s), &[0, 1, 2, 5])));
    add("autowah", "mod", "Auto-wah", "Auto wah", 100.0, vec![p("depth", "Profondeur", "Depth", 0.0, 100.0, 65.0, "%", LIN), p("fb", "Résonance", "Resonance", 0.0, 100.0, 45.0, "%", LIN), p("att", "Attaque", "Attack", 1.0, 100.0, 10.0, "ms", LOG), p("rel", "Relâchement", "Release", 20.0, 1000.0, 150.0, "ms", LOG)], |s| Box::new(Skip(Mod::new(2, s), &[2, 3, 5, 6])));
    add("chorus", "mod", "Chorus", "Chorus", 50.0, md(0.8, 45.0, 0.0, 90.0, vec![]), |s| Box::new(Mod::new(3, s))); add("ensemble", "mod", "Chorus stéréo", "Stereo chorus", 60.0, md(0.6, 50.0, 0.0, 120.0, vec![]), |s| Box::new(Mod::new(4, s)));
    add("widener", "mod", "Élargisseur", "Widener", 100.0, vec![p("width", "Largeur", "Width", 0.0, 100.0, 45.0, "%", LIN), p("haas", "Décalage", "Offset", 1.0, 30.0, 11.0, "ms", LIN), p("lo", "Graves mono", "Mono below", 20.0, 500.0, 150.0, "Hz", LOG)], |_| Box::new(Widener { w: 0.45, h: 11.0, lo: 150.0, d: Delay::new(4096), f: Default::default() }));
    add("phaser", "mod", "Phaser doux", "Soft phaser", 50.0, md(0.4, 60.0, 30.0, 60.0, vec![]), |s| Box::new(Mod::new(5, s))); add("phaser_deep", "mod", "Phaser profond", "Deep phaser", 50.0, md(0.2, 75.0, 60.0, 90.0, vec![]), |s| Box::new(Mod::new(6, s)));
    add("flanger", "mod", "Flanger", "Flanger", 50.0, md(0.25, 70.0, 55.0, 90.0, vec![p("delay", "Retard", "Delay", 0.2, 10.0, 3.0, "ms", LOG)]), |s| Box::new(Mod::new(7, s)));
    add("tremolo", "mod", "Trémolo", "Tremolo", 100.0, { let mut v = rate_ps(5.0, 20.0).to_vec(); v.push(p("depth", "Profondeur", "Depth", 0.0, 100.0, 60.0, "%", LIN)); v.push(p("phase", "Phase stéréo", "Stereo phase", 0.0, 180.0, 0.0, "°", LIN)); v.push(p("shape", "Forme carrée", "Squareness", 0.0, 100.0, 0.0, "%", LIN)); v }, |s| Box::new(Skip(Mod::new(8, s), &[0, 1, 2, 4, 5])));
    add("vibrato", "mod", "Vibrato", "Vibrato", 100.0, { let mut v = rate_ps(5.5, 12.0).to_vec(); v.push(p("depth", "Profondeur", "Depth", 0.0, 100.0, 20.0, "%", LIN)); v.push(p("phase", "Phase stéréo", "Stereo phase", 0.0, 180.0, 0.0, "°", LIN)); v }, |s| Box::new(Skip(Mod::new(9, s), &[0, 1, 2, 4])));

    let cr = |b: f32, r: f32, d: f32, t: f32| vec![p("bits", "Bits", "Bits", 2.0, 16.0, b, "bits", LIN), p("rate", "Fréquence", "Sample rate", 1000.0, 48000.0, r, "Hz", LOG), p("dith", "Dither", "Dither", 0.0, 100.0, d, "%", LIN), p("tone", "Tonalité", "Tone", 500.0, 20000.0, t, "Hz", LOG)];
    add("bitcrusher", "dist", "Bitcrusher", "Bitcrusher", 100.0, cr(8.0, 12000.0, 0.0, 14000.0), |s| mk("bitcrusher", s)); let mut lf = cr(12.0, 22000.0, 30.0, 8000.0); lf.push(p("wow", "Pleurage", "Wow", 0.0, 100.0, 30.0, "%", LIN)); add("lofi", "dist", "Lo-fi sampler", "Lo-fi sampler", 100.0, lf, |s| mk("lofi", s));
    let ds = |d: f32, t: f32, x: Option<(&'static str, &'static str)>| { let mut v = vec![p("drive", "Drive", "Drive", 0.0, 100.0, d, "%", LIN), p("tone", "Tonalité", "Tone", 0.0, 100.0, t, "%", LIN), p("level", "Niveau", "Level", -24.0, 12.0, 0.0, "dB", LIN), tog("os", "Haute qualité x4", "4x oversampling", 1.0)]; if let Some((a, b)) = x { v.push(p("extra", a, b, 0.0, 100.0, 50.0, "%", LIN)); } v };
    add("dist_blues", "dist", "Overdrive blues", "Blues overdrive", 100.0, ds(35.0, 60.0, None), |_| Box::new(Dist::new(0))); add("dist_tube", "dist", "Overdrive à lampe", "Tube overdrive", 100.0, ds(40.0, 65.0, None), |s| mk("dist_tube", s)); add("fuzz_vintage", "dist", "Fuzz vintage", "Vintage fuzz", 100.0, ds(55.0, 55.0, Some(("Asymétrie", "Bias"))), |_| Box::new(Dist::new(2)));
    add("fuzz_thick", "dist", "Fuzz épais", "Thick fuzz", 100.0, ds(65.0, 50.0, Some(("Creux médium", "Mid scoop"))), |_| Box::new(Dist::new(3))); add("metal", "dist", "Métal", "Metal", 100.0, ds(70.0, 65.0, Some(("Creux médium", "Mid scoop"))), |_| Box::new(Dist::new(4))); add("dist_classic", "dist", "Disto classique", "Classic distortion", 100.0, ds(50.0, 60.0, None), |_| Box::new(Dist::new(5)));

    add("exciter", "sat", "Exciter", "Exciter", 100.0, vec![p("freq", "Fréquence", "Frequency", 1000.0, 10000.0, 3500.0, "Hz", LOG), p("drive", "Drive", "Drive", 0.0, 100.0, 40.0, "%", LIN), p("amt", "Harmoniques", "Harmonics", 0.0, 100.0, 30.0, "%", LIN)], |s| mk("exciter", s));
    add("tape", "sat", "Simulateur de bande", "Tape simulator", 100.0, vec![p("drive", "Drive", "Drive", 0.0, 100.0, 35.0, "%", LIN), p("wow", "Pleurage", "Wow & flutter", 0.0, 100.0, 12.0, "%", LIN), p("age", "Usure", "Age", 0.0, 100.0, 25.0, "%", LIN), p("bump", "Bosse grave", "Head bump", 0.0, 6.0, 2.0, "dB", LIN), p("hiss", "Souffle", "Hiss", 0.0, 100.0, 0.0, "%", LIN)], |s| mk("tape", s));

    let rv = |pre: f32, dec: f32, sz: f32, dm: f32, lc: f32, hc: f32, dk: f32, ex: Vec<P>| { let mut v = vec![p("pre", "Pré-délai", "Pre-delay", 0.0, 250.0, pre, "ms", LIN), p("decay", "Durée", "Decay", 0.1, 12.0, dec, "s", LOG), p("size", "Taille", "Size", 0.0, 100.0, sz, "%", LIN), p("damp", "Amortissement", "Damping", 0.0, 100.0, dm, "%", LIN), p("lc", "Coupe-bas", "Low cut", 20.0, 1000.0, lc, "Hz", LOG), p("hc", "Coupe-haut", "High cut", 1000.0, 20000.0, hc, "Hz", LOG), p("width", "Largeur", "Width", 0.0, 100.0, 100.0, "%", LIN), p("duck", "Ducking", "Ducking", 0.0, 100.0, dk, "%", LIN)]; v.extend(ex); v };
    add("rev_room", "reverb", "Réverbe pièce", "Room reverb", 22.0, rv(6.0, 0.8, 40.0, 45.0, 120.0, 9000.0, 0.0, vec![]), |s| mk("rev_room", s)); add("rev_vocal", "reverb", "Réverbe vocale", "Vocal reverb", 22.0, rv(35.0, 2.0, 50.0, 40.0, 250.0, 8000.0, 55.0, vec![]), |s| Box::new(Rev::new(1, s)));
    add("rev_shimmer", "reverb", "Réverbe shimmer", "Shimmer reverb", 35.0, rv(20.0, 4.5, 75.0, 35.0, 250.0, 10000.0, 0.0, vec![p("shim", "Shimmer", "Shimmer", 0.0, 100.0, 45.0, "%", LIN)]), |s| Box::new(Rev::new(2, s))); add("rev_hybrid", "reverb", "Réverbe hybride", "Hybrid reverb", 25.0, rv(12.0, 2.2, 60.0, 40.0, 150.0, 11000.0, 0.0, vec![p("early", "Réflexions", "Early reflections", 0.0, 100.0, 45.0, "%", LIN)]), |s| Box::new(Rev::new(3, s)));
    add("rev_spring", "reverb", "Réverbe à ressorts", "Spring reverb", 25.0, rv(0.0, 2.2, 60.0, 55.0, 150.0, 4500.0, 0.0, vec![]), |s| Box::new(Rev::new(6, s))); add("rev_studio", "reverb", "Réverbe studio", "Studio plate", 22.0, rv(10.0, 1.6, 55.0, 25.0, 200.0, 13000.0, 0.0, vec![]), |s| Box::new(Rev::new(4, s)));
    let mut cv = rv(10.0, 1.2, 50.0, 0.0, 120.0, 12000.0, 0.0, vec![sel("ir", "Lieu", "Space", "Salle|Plaque|Église|Couloir|Placard", 0.0)]); cv[1].max = 1.5; add("rev_conv", "reverb", "Réverbe à convolution", "Convolution reverb", 25.0, cv.into_iter().filter(|q| q.k != "damp").collect(), |s| Box::new(Skip(Rev::new(5, s), &[0, 1, 2, 4, 5, 6, 7, 8])));

    add("gain", "util", "Gain", "Gain", 100.0, vec![p("gain", "Gain", "Gain", -60.0, 24.0, 0.0, "dB", LIN), tog("il", "Inverser phase G", "Invert L", 0.0), tog("ir", "Inverser phase D", "Invert R", 0.0), tog("mono", "Mono", "Mono", 0.0), p("bal", "Balance", "Balance", -100.0, 100.0, 0.0, "%", LIN)], |_| Box::new(Util { g: 0.0, il: false, ir: false, mono: false, bal: 0.0 }));
    add("reverse", "util", "Reverse", "Reverse", 100.0, vec![sel("div", "Segment", "Segment", DIVS, 4.0), p("fade", "Fondu", "Fade", 1.0, 100.0, 8.0, "ms", LOG)], |s| Box::new(Reverse { d: 4, fade: 8.0, b: [vec![0.0; (s * 8.0) as usize], vec![0.0; (s * 8.0) as usize]], w: 0, seg: 0 }));
    add("width", "util", "Largeur stéréo", "Stereo width", 100.0, vec![p("width", "Largeur", "Width", 0.0, 200.0, 100.0, "%", LIN), p("lo", "Graves mono", "Mono below", 20.0, 500.0, 20.0, "Hz", LOG)], |_| Box::new(Width { w: 1.0, lo: 20.0, f: OnePole::default() }));
    add("mono_st", "util", "Mono vers stéréo", "Mono to stereo", 100.0, vec![p("width", "Largeur", "Width", 0.0, 100.0, 60.0, "%", LIN), p("lo", "Graves mono", "Mono below", 20.0, 1000.0, 350.0, "Hz", LOG), sel("src", "Micro branché", "Mic input", "Auto|Les deux|Gauche|Droite", 0.0)], |s| { let n = (s * 0.02) as usize; Box::new(MonoSt { w: 0.6, lo: 350.0, src: 0, mm: 0.0, mz: 0.0, e: Default::default(), g: [0.5, 0.5, 1.0], hp: Default::default(), lp: OnePole::default(), d: Delay::new(n), ap: [Delay::new(n), Delay::new(n), Delay::new(n)] }) });

    // Inventions : elles sont décrites dans INVENTIONS.md.
    neo::add_all(&mut add);
    v
}
/// Réutilise un effet en n'exposant qu'une partie de ses réglages.
struct Skip<T: Fx>(T, &'static [usize]);
impl<T: Fx> Fx for Skip<T> { fn set(&mut self, i: usize, v: f32) { if let Some(k) = self.1.get(i) { self.0.set(*k, v) } } fn run(&mut self, l: &mut [f32], r: &mut [f32], c: &Ctx) { self.0.run(l, r, c) } fn lat(&self) -> usize { self.0.lat() } fn full(&self) -> bool { self.0.full() } fn ready(&mut self, sr: f32) { self.0.ready(sr) } fn direct(&mut self) { self.0.direct() } fn probe(&self) -> [f32; 2] { self.0.probe() } }

// ───────────── Emplacement d'effet : lissage, dosage, bypass, latence ─────────────
pub struct Slot { sr: f32, pub ty: usize, fx: Bx, tgt: [f32; MAXP], cur: [f32; MAXP], n: usize, pub mix: f32, mc: f32, pub on: bool, oc: f32, dry: [Delay; 2], pub sc: i32, dl: Vec<f32>, dr: Vec<f32>, k: f32, pub settled: bool }
impl Slot {
    pub fn new(ty: usize, sr: f32) -> Self { let d = &catalog()[ty]; let mut fx = (d.mk)(sr); let (mut t, n) = ([0.0; MAXP], d.ps.len()); for (i, q) in d.ps.iter().enumerate() { t[i] = q.def; fx.set(i, q.def); }
        Self { sr, ty, fx, tgt: t, cur: t, n, mix: d.mix * 0.01, mc: d.mix * 0.01, on: true, oc: 1.0, dry: [Delay::new(4096), Delay::new(4096)], sc: -1, dl: vec![0.0; BLOCK], dr: vec![0.0; BLOCK], k: 1.0 - coef(12.0, sr / 32.0), settled: false } }
    /// Effet fourni de l'extérieur (plugin). Il porte ses propres réglages ; la case garde le dosage, l'arrêt et la compensation du retard.
    pub fn ext(fx: Bx, sr: f32) -> Self { let mut s = Self::new(0, sr); s.fx = fx; s.ty = usize::MAX; s.n = 0; s.mix = 1.0; s.mc = 1.0; s.settled = true; s }
    pub fn dehors(&self) -> bool { self.ty == usize::MAX }
    pub fn set(&mut self, i: usize, v: f32) { if i < self.n { let q = &catalog()[self.ty].ps[i]; if v.is_finite() { self.tgt[i] = v.clamp(q.min, q.max); self.settled = false; } } }
    /// Applique tout de suite les réglages (chargement de projet, export).
    pub fn snap(&mut self) { for i in 0..self.n { self.cur[i] = self.tgt[i]; self.fx.set(i, self.cur[i]); } self.mc = self.mix; self.oc = if self.on { 1.0 } else { 0.0 }; self.settled = true; self.fx.ready(self.sr); }
    pub fn lat(&self) -> usize { self.fx.lat() }
    pub fn direct(&mut self) { self.fx.direct(); }
    pub fn probe(&self) -> [f32; 2] { self.fx.probe() }
    fn smooth(&mut self, k: f32) { if self.settled { return; } let ps = &catalog()[self.ty].ps; let mut all = true; for i in 0..self.n { if self.cur[i] != self.tgt[i] { let d = self.tgt[i] - self.cur[i]; let r = ps[i].max - ps[i].min; self.cur[i] = if ps[i].t >= SEL || d.abs() < r * 2e-4 { self.tgt[i] } else { all = false; self.cur[i] + d * k }; self.fx.set(i, self.cur[i]); } } self.settled = all; }
    pub fn run(&mut self, l: &mut [f32], r: &mut [f32], c: &Ctx) {
        let n = l.len(); let lat = self.fx.lat(); self.dl[..n].copy_from_slice(l); self.dr[..n].copy_from_slice(r);
        if self.fx.full() { let k = 1.0 - (1.0 - self.k).powi(4); self.smooth(k); self.fx.run(l, r, c); } else { let mut i = 0; while i < n { let e = (i + 32).min(n); let k = self.k; self.smooth(k); let cx = Ctx { sr: c.sr, bpm: c.bpm, beat: c.beat + i as f64 * c.bpm as f64 / 60.0 / c.sr as f64, playing: c.playing, sc: c.sc.map(|(a, b)| (&a[i..e], &b[i..e])) }; self.fx.run(&mut l[i..e], &mut r[i..e], &cx); i = e; } }
        let on = if self.on { 1.0 } else { 0.0 }; let st = 1.0 / (0.012 * c.sr);
        for i in 0..n { self.dry[0].push(self.dl[i]); self.dry[1].push(self.dr[i]); self.oc += (on - self.oc).clamp(-st, st); self.mc += (self.mix - self.mc) * 0.004; let w = self.mc * self.oc; let (a, b) = (self.dry[0].at(lat), self.dry[1].at(lat)); let (x, y) = (if l[i].is_finite() { l[i] } else { 0.0 }, if r[i].is_finite() { r[i] } else { 0.0 }); l[i] = a + (x - a) * w; r[i] = b + (y - b) * w; }
    }
}
pub fn catalog_json() -> String {
    let e = |s: &str| s.replace('\\', "\\\\").replace('"', "\\\""); let mut o = String::from("[");
    for (i, d) in catalog().iter().enumerate() { if i > 0 { o.push(','); } o += &format!("{{\"id\":\"{}\",\"cat\":\"{}\",\"fr\":\"{}\",\"en\":\"{}\",\"mix\":{},\"ps\":[", d.id, d.cat, e(d.fr), e(d.en), d.mix);
        for (j, q) in d.ps.iter().enumerate() { if j > 0 { o.push(','); } o += &format!("{{\"k\":\"{}\",\"fr\":\"{}\",\"en\":\"{}\",\"min\":{},\"max\":{},\"def\":{},\"unit\":\"{}\",\"t\":{}}}", q.k, e(q.fr), e(q.en), q.min, q.max, q.def, e(q.unit), q.t); } o += "]}"; }
    o.push(']'); o
}

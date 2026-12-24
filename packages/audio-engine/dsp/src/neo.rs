//! Inventions NewLabs : douze effets qui écoutent le son avant d'agir. Concepts, essais et limites : voir INVENTIONS.md.
use super::*;

#[inline] fn semi(x: f32) -> f32 { exp2f(x / 12.0) }
#[inline] fn uni(r: &mut Rng) -> f32 { r.next() * 0.5 + 0.5 }
/// Placement à puissance constante, gain 1 au centre.
#[inline] fn pan(p: f32) -> (f32, f32) { let a = (p.clamp(-1.0, 1.0) + 1.0) * 0.125; (1.414_213_5 * sin1(a + 0.25), 1.414_213_5 * sin1(a)) }
#[inline] fn cubic(y0: f32, y1: f32, y2: f32, y3: f32, f: f32) -> f32 { let c1 = 0.5 * (y2 - y0); let c2 = y0 - 2.5 * y1 + 2.0 * y2 - 0.5 * y3; let c3 = 0.5 * (y3 - y0) + 1.5 * (y1 - y2); ((c3 * f + c2) * f + c1) * f + y1 }
/// Arrondit seulement ce qui dépasse 0,7.
#[inline] fn soft(x: f32) -> f32 { let a = x.abs(); if a <= 0.7 { x } else { (0.7 + 0.3 * ((a - 0.7) / 0.3).tanh()).copysign(x) } }
fn lvl_p(d: f32) -> P { p("lvl", "Niveau", "Level", -40.0, 6.0, d, "dB", LIN) }
fn wid_p(d: f32) -> P { p("wid", "Largeur", "Width", 0.0, 100.0, d, "%", LIN) }
#[inline] fn lin(v: f32) -> f32 { if v <= -39.5 { 0.0 } else { db(v) } }

// ───────────── L'oreille commune ─────────────
/// Écoute partagée : hauteur, présence, attaques, brillance, et intensité mesurée par rapport à l'habitude de la personne (jamais un seuil absolu).
struct Ear { sr: f32, det: Detector, hp: OnePole, e: Env, h: Env, fa: Env, sl: Env, avg: f32, cnt: f32, lvl: f32, hf: f32, act: bool, v: bool, upd: bool, on: bool, refr: i32, quiet: u32, run: u32, n: f32, f: f32 }
impl Ear {
    fn new(sr: f32) -> Self { let mut q = Self { sr, det: Detector::new(sr), hp: OnePole::default(), e: Env::default(), h: Env::default(), fa: Env::default(), sl: Env::default(), avg: 0.0, cnt: 0.0, lvl: 0.0, hf: 0.0, act: false, v: false, upd: false, on: false, refr: 0, quiet: 1 << 20, run: 0, n: 57.0, f: 220.0 };
        q.hp.set(3500.0, sr); q.e.set(1.5, 45.0, sr); q.h.set(1.0, 20.0, sr); q.fa.set(0.4, 18.0, sr); q.sl.set(25.0, 90.0, sr); q }
    #[inline] fn push(&mut self, x: f32) {
        let a = x.abs(); self.lvl = self.e.run(a); let hh = self.hp.hp(x).abs(); self.hf = self.h.run(hh);
        if self.lvl > 0.0015 && self.lvl > self.avg * 0.15 { self.cnt = (self.cnt + 1.0).min(self.sr * 4.0); self.avg += (self.lvl - self.avg) / self.cnt.max(480.0); }
        if self.act { if self.lvl < (self.avg * 0.1).max(0.001) { self.act = false; } } else if self.lvl > (self.avg * 0.2).max(0.002) { self.act = true; }
        if self.act { self.quiet = 0; self.run = self.run.saturating_add(1); } else { self.quiet = self.quiet.saturating_add(1); if self.quiet as f32 > self.sr * 0.2 { self.run = 0; } }
        let (f, s) = (self.fa.run(a), self.sl.run(a)); self.on = false; self.refr -= 1;
        if self.refr <= 0 && f > s * 1.6 + (self.avg * 0.12).max(0.002) { self.on = true; self.refr = (self.sr * 0.07) as i32; }
        self.upd = self.det.push(x); if self.upd { self.v = self.det.conf > 0.55 && self.det.level > 0.0008; if self.v { self.f = self.det.f0; self.n = 69.0 + 12.0 * log2f(self.f / 440.0); } }
    }
    /// Écart en dB entre maintenant et le niveau habituel.
    fn rel(&self) -> f32 { if self.avg < 1e-5 { -24.0 } else { to_db(self.lvl / self.avg).clamp(-24.0, 12.0) } }
    /// 0 : bien plus doux que d'habitude. 1 : bien plus fort.
    fn react(&self) -> f32 { ((self.rel() + 9.0) / 15.0).clamp(0.0, 1.0) }
    fn bright(&self) -> f32 { (self.hf / (self.lvl + 1e-6) * 1.6).clamp(0.0, 1.0) }
}
/// Petit espace diffus partagé (4 lignes croisées).
struct Halo { ln: [Delay; 4], lp: [OnePole; 4], len: [usize; 4], g: f32 }
impl Halo {
    fn new(sr: f32, size: f32, g: f32, hc: f32) -> Self { let mut lp = [OnePole::default(); 4]; for q in &mut lp { q.set(hc, sr); } let len = [0.0297, 0.0371, 0.0411, 0.0437].map(|t: f32| (t * size * sr) as usize); Self { ln: len.map(Delay::new), lp, len, g } }
    #[inline] fn run(&mut self, x: f32) -> (f32, f32) { let mut o = [0.0; 4]; for j in 0..4 { o[j] = self.ln[j].at(self.len[j] - 1); o[j] = self.lp[j].lp(o[j]); } let s = 0.5 * (o[0] + o[1] + o[2] + o[3]); for j in 0..4 { self.ln[j].push(flush(x + (o[j] - s) * self.g)); } (o[0] + o[2], o[1] - o[3]) }
}
/// STFT à deux voies réelles pour le prix d'une (recouvrement 75 %). Retard = n.
struct Duo { n: usize, hop: usize, fft: Fft, win: Vec<f32>, inp: [Vec<f32>; 2], out: [Vec<f32>; 2], i: usize, c: usize, re: Vec<f32>, im: Vec<f32>, s: [Vec<f32>; 4] }
impl Duo {
    fn new(n: usize) -> Self { let z = || vec![0.0; n]; let h = || vec![0.0; n / 2 + 1]; Self { n, hop: n / 4, fft: Fft::new(n), win: (0..n).map(|i| (0.5 - 0.5 * (std::f32::consts::TAU * i as f32 / n as f32).cos()).sqrt()).collect(), inp: [z(), z()], out: [z(), z()], i: 0, c: 0, re: z(), im: z(), s: [h(), h(), h(), h()] } }
    /// `f` reçoit [réel A, imag A, réel B, imag B] et y écrit les spectres de gauche et de droite.
    #[inline] fn run<F: FnMut(&mut [Vec<f32>; 4])>(&mut self, a: f32, b: f32, mut f: F) -> (f32, f32) {
        let n = self.n; let m = n - 1; self.inp[0][self.i] = a; self.inp[1][self.i] = b; let y = (self.out[0][self.i], self.out[1][self.i]); self.out[0][self.i] = 0.0; self.out[1][self.i] = 0.0; self.i = (self.i + 1) & m; self.c += 1;
        if self.c == self.hop { self.c = 0;
            for k in 0..n { let j = (self.i + k) & m; self.re[k] = self.inp[0][j] * self.win[k]; self.im[k] = self.inp[1][j] * self.win[k]; } self.fft.run(&mut self.re, &mut self.im, false);
            for k in 0..=n / 2 { let q = (n - k) & m; self.s[0][k] = 0.5 * (self.re[k] + self.re[q]); self.s[1][k] = 0.5 * (self.im[k] - self.im[q]); self.s[2][k] = 0.5 * (self.im[k] + self.im[q]); self.s[3][k] = 0.5 * (self.re[q] - self.re[k]); }
            f(&mut self.s); for e in [0, n / 2] { self.s[1][e] = 0.0; self.s[3][e] = 0.0; }
            for k in 0..=n / 2 { let (a, b, c, d) = (self.s[0][k], self.s[1][k], self.s[2][k], self.s[3][k]); let q = (n - k) & m; self.re[k] = a - d; self.im[k] = b + c; self.re[q] = a + d; self.im[q] = c - b; }
            self.fft.run(&mut self.re, &mut self.im, true);
            for k in 0..n { let j = (self.i + k) & m; let w = self.win[k] * 0.5; self.out[0][j] += self.re[k] * w; self.out[1][j] += self.im[k] * w; } }
        y
    }
}
/// Moyenne glissante de `x` sur 2w+1 raies : l'enveloppe du timbre, sans les harmoniques.
fn blur(x: &[f32], w: usize, cs: &mut Vec<f32>, o: &mut [f32]) { let n = x.len(); cs.resize(n + 1, 0.0); cs[0] = 0.0; for i in 0..n { cs[i + 1] = cs[i] + x[i]; } for i in 0..n { let (a, b) = (i.saturating_sub(w), (i + w + 1).min(n)); o[i] = ((cs[b] - cs[a]) / (b - a) as f32).max(0.0); } }

// ───────────── 1. Gorge : l'effort vocal, sans toucher au volume ─────────────
const GB: usize = 9;
struct Gorge { ear: Ear, eff: f32, rasp: f32, air: f32, suit: f32, t: f32, ph: f32, jit: OnePole, rng: Rng, eq: [Biquad; 4], an: [Biquad; GB], sy: [Biquad; GB], ev: [Env; GB], ng: [f32; GB], ov: [Over; 2], li: f32, lo: f32, g: f32, rd: f32, vg: f32 }
impl Gorge {
    fn new(sr: f32) -> Self { let (mut an, mut ev, mut ng) = ([Biquad::default(); GB], [Env::default(); GB], [0.0; GB]); for b in 0..GB { let f = 420.0 * (22.0f32).powf(b as f32 / (GB - 1) as f32); an[b].set(Bq::Bp, f, 2.4, 0.0, sr); ev[b].set(3.0, 22.0, sr); ng[b] = 1.11 / (0.577 * (1.5708 * f / 2.4 / (sr * 0.5)).sqrt()) * (f / 700.0).max(1.0).powf(-0.3); }
        let mut j = OnePole::default(); j.set(35.0, sr); Self { ear: Ear::new(sr), eff: 0.4, rasp: 0.0, air: 0.0, suit: 0.0, t: 0.0, ph: 0.0, jit: j, rng: Rng(8123), eq: Default::default(), sy: an, an, ev, ng, ov: [Over::new(), Over::new()], li: 0.0, lo: 0.0, g: 1.0, rd: 0.0, vg: 0.0 } }
}
impl Fx for Gorge {
    fn set(&mut self, i: usize, v: f32) { let v = v * 0.01; match i { 0 => self.eff = v, 1 => self.rasp = v, 2 => self.air = v, _ => self.suit = v } }
    fn lat(&self) -> usize { 8 }
    fn probe(&self) -> [f32; 2] { [self.t, self.rd] }
    fn run(&mut self, l: &mut [f32], r: &mut [f32], c: &Ctx) {
        let re = self.ear.react(); let follow = lerp(1.0, re * 1.5, self.suit); let k = 1.0 - (-(l.len() as f32) / (0.03 * c.sr)).exp(); self.t += ((self.eff * follow).clamp(-1.0, 1.0) - self.t) * k; self.rd += ((self.rasp * follow).min(1.0) - self.rd) * k; self.vg += (if self.ear.v { 1.0 } else { 0.0 } - self.vg) * k;
        let (po, ne) = (self.t.max(0.0), (-self.t).max(0.0));
        self.eq[0].set(Bq::LowShelf, 230.0, 0.7, -10.0 * po + 4.0 * ne, c.sr); self.eq[1].set(Bq::Peak, 1100.0, 0.9, 5.0 * po - 2.0 * ne, c.sr); self.eq[2].set(Bq::Peak, 3000.0, 0.7, 13.0 * po - 6.0 * ne, c.sr); self.eq[3].set(Bq::HighShelf, 5200.0, 0.7, 6.0 * po - 10.0 * ne, c.sr);
        let air = (self.air * 0.9 + ne * 1.1).min(1.4); let keep = 1.0 - ne * 0.93; let dr = (0.25 + po * 1.6) / (self.ear.avg * 2.2 + 0.004); let sat = (po * 1.3).min(1.0); let sl = 1.0 - coef(350.0, c.sr);
        for i in 0..l.len() { let x = 0.5 * (l[i] + r[i]); self.ear.push(x);
            // Souffle façonné par la bouche, qui bat avec la glotte.
            let nz = self.rng.next(); let mut br = 0.0; if air > 0.001 { for b in 0..GB { let y = self.an[b].run(x, 0); let e = self.ev[b].run(y.abs()); br += self.sy[b].run(nz, 0) * e * self.ng[b]; } }
            let w = self.jit.lp(nz) * 6.0; self.ph += self.ear.f * 0.5 * (1.0 + 0.05 * w) / c.sr; self.ph -= self.ph.floor(); let two = sin1(self.ph * 2.0); br *= air * (0.8 + 0.35 * two * self.vg);
            // Rocaille : une période de la gorge sur deux est écrasée, l'octave du dessous apparaît.
            let m = 0.5 + 0.5 * sin1(self.ph); let q = self.rd * self.vg; let am = 1.0 - q * (0.88 * m * m + 0.25 * w.clamp(-1.0, 1.0) * m);
            let inp = [l[i], r[i]]; let mut o = [0.0; 2]; for ch in 0..2 { let mut y = inp[ch] * am; for f in &mut self.eq { y = f.run(y, ch); } y = y * keep + br; o[ch] = self.ov[ch].run(y, |u| { let z = u * dr; let s = (z + 0.18 * z * z / (1.0 + z * z)) / (1.0 + (z * z) * 0.55).sqrt(); lerp(u, s / dr, sat) }); }
            // Même volume qu'à l'entrée : seul l'effort change.
            self.li += (inp[0] * inp[0] + inp[1] * inp[1] - self.li) * sl; self.lo += (o[0] * o[0] + o[1] * o[1] - self.lo) * sl; if self.li > 1e-7 { let t = ((self.li + 1e-9) / (self.lo + 1e-9)).sqrt().clamp(0.2, 4.0); self.g += (t - self.g) * sl * 2.0; }
            l[i] = soft(o[0] * self.g); r[i] = soft(o[1] * self.g); }
    }
}

// ───────────── 2. Théâtre : exagère ou efface l'expression ─────────────
struct Stage { ear: Ear, ps: Psola, mel: f32, pente: f32, trem: f32, dyn_: f32, mem: f32, base: f32, init: bool, s: f32, tp: f32, ph: f32, rng: Rng, jr: f32, gd: Delay, g: f32 }
impl Fx for Stage {
    fn set(&mut self, i: usize, v: f32) { match i { 0 => self.mel = v * 0.01, 1 => self.pente = v * 0.01, 2 => self.trem = v * 0.01, 3 => self.dyn_ = v * 0.01, _ => self.mem = v } }
    fn lat(&self) -> usize { self.ps.lat }
    fn probe(&self) -> [f32; 2] { [self.ear.n - self.base, self.s] }
    fn run(&mut self, l: &mut [f32], r: &mut [f32], c: &Ctx) {
        let kb = 1.0 - (-0.005 / self.mem.max(0.05)).exp(); let ks = 1.0 - coef(9.0, c.sr); let gt = if self.ear.act { (self.ear.rel() * self.dyn_ * 0.9).clamp(-18.0, 9.0) } else { 0.0 }; let gt = db(gt); let kg = 1.0 - coef(12.0, c.sr);
        for i in 0..l.len() { let x = 0.5 * (l[i] + r[i]); self.ear.push(x); if self.ear.upd && self.ear.v { if !self.init { self.init = true; self.base = self.ear.n; } let d = self.ear.n - self.base; self.base += d * if d.abs() > 9.0 { kb * 4.0 } else { kb }; }
            self.tp = if self.ear.run == 0 { 0.0 } else { self.tp + 1.0 / c.sr }; self.ph += (5.6 + self.jr * 1.6) / c.sr; if self.ph >= 1.0 { self.ph -= 1.0; self.jr = self.rng.next(); }
            let far = (self.tp / 2.4).min(1.0); let t = if self.ear.v { ((self.ear.n - self.base) * (self.mel - 1.0)).clamp(-9.0, 9.0) } else { 0.0 } + self.pente * 6.0 * far + self.trem * (0.35 + 0.5 * far) * sin1(self.ph) * (1.0 + 0.4 * self.jr);
            self.s += (t - self.s) * ks; self.g += (gt - self.g) * kg; self.gd.push(self.g); let y = self.ps.run(x, self.ear.f, self.ear.v, semi(self.s), semi(self.s * 0.12)) * self.gd.at(self.ps.lat); l[i] = y; r[i] = y; }
    }
}

// ───────────── 3. Chimère : un personnage par syllabe ─────────────
/// Hauteur, formants, aigus (dB), et note figée (0 = suit la voix).
const CAST: [&[(f32, f32, f32, f32)]; 5] = [&[(0.0, 0.0, 0.0, 0.0), (-7.0, -4.0, -3.0, 0.0)], &[(0.0, 0.0, 0.0, 0.0), (7.0, 4.5, 2.0, 0.0), (-5.0, -3.0, -2.0, 0.0), (12.0, 6.5, 3.0, 0.0)], &[(-12.0, -6.0, -2.0, 0.0), (4.0, 9.0, 4.0, 0.0), (-7.0, 4.0, 2.0, 0.0), (-3.0, -10.0, -6.0, 0.0)], &[(0.0, 0.0, 3.0, 45.0), (0.0, 3.0, 5.0, 57.0), (0.0, -4.0, 0.0, 40.0), (0.0, 5.0, 4.0, 52.0)], &[(10.0, 7.0, 3.0, 0.0), (-4.0, 6.0, 2.0, 0.0), (14.0, 3.0, 2.0, 0.0), (3.0, 10.0, 5.0, 0.0)]];
struct Chimera { ear: Ear, ps: Psola, cast: usize, when: usize, rnd: bool, gap: f32, mor: f32, wid: f32, i: usize, last: i64, pv: bool, since: f32, cur: [f32; 4], fx: f32, rng: Rng, hs: OnePole, pk: f32, dip: bool }
impl Fx for Chimera {
    fn set(&mut self, i: usize, v: f32) { match i { 0 => { self.cast = v as usize; self.i = 0; } 1 => self.when = v as usize, 2 => self.rnd = v > 0.5, 3 => self.gap = v * 0.01, 4 => self.mor = v, _ => self.wid = v * 0.01 } }
    fn lat(&self) -> usize { self.ps.lat }
    fn probe(&self) -> [f32; 2] { [self.i as f32, CAST[self.cast.min(4)].len() as f32] }
    fn run(&mut self, l: &mut [f32], r: &mut [f32], c: &Ctx) {
        let cs = CAST[self.cast.min(4)]; let n = cs.len(); let k = 1.0 - coef(self.mor * 0.4, c.sr); if self.i >= n { self.i = 0; } self.hs.set(2200.0, c.sr);
        for i in 0..l.len() { let x = 0.5 * (l[i] + r[i]); self.ear.push(x); self.since += 1.0 / c.sr; let vo = self.ear.v && !self.pv; self.pv = self.ear.v; let mut go = false;
            self.pk = self.pk.max(self.ear.lvl); if self.ear.lvl < self.pk * 0.5 { self.dip = true; } let syl = self.dip && (self.ear.on || vo) && self.ear.lvl > self.ear.avg * 0.2; if syl { self.dip = false; self.pk = self.ear.lvl; }
            match self.when { 0 => go = syl && self.since > 0.13, 1 => go = self.ear.run == 1 && self.since > 0.15, 2 => { let b = (if c.playing { c.beat + i as f64 * c.bpm as f64 / 60.0 / c.sr as f64 } else { self.since as f64 * c.bpm as f64 / 60.0 + self.last as f64 }).floor() as i64; if b != self.last { self.last = b; go = true; } } _ => if self.ear.upd && self.ear.act { self.i = ((self.ear.react() * n as f32) as usize).min(n - 1); } }
            if go { self.since = 0.0; self.i = if self.rnd && n > 2 { (self.i + 1 + (uni(&mut self.rng) * (n - 1) as f32) as usize % (n - 1)) % n } else { (self.i + 1) % n }; }
            let q = cs[self.i]; let pn = if n > 1 { self.i as f32 / (n - 1) as f32 * 2.0 - 1.0 } else { 0.0 }; let t = [q.0 * self.gap, q.1 * self.gap, q.2 * self.gap, pn * self.wid]; for j in 0..4 { self.cur[j] += (t[j] - self.cur[j]) * k; } self.fx += (if q.3 > 0.0 { self.gap.min(1.0) } else { 0.0 } - self.fx) * k;
            let mut rt = semi(self.cur[0]); if self.fx > 0.001 { let tn = if q.3 > 0.0 { q.3 } else { 48.0 }; rt *= semi((tn - self.ear.n) * self.fx); }
            let y = self.ps.run(x, self.ear.f, self.ear.v, rt, semi(self.cur[1])); let h = self.hs.hp(y); let y = y + h * (db(self.cur[2]) - 1.0); let (a, b) = pan(self.cur[3]); l[i] = y * a; r[i] = y * b; }
    }
}

// ───────────── 4. Matière : la parole portée par une autre matière ─────────────
const MATS: &str = "Archet|Eau|Feu|Métal|Verre|Essaim";
struct Bub { f: f32, ph: f32, g: f32, d: f32, up: f32 }
struct Matter { ear: Ear, mat: usize, cons: f32, tr: f32, gr: f32, vie: f32, wid: f32, st: Duo, f: f32, ph: [f32; 16], wk: [f32; 16], bub: Vec<Bub>, rng: Rng, lp: [OnePole; 3], sv: Svf, pw: Vec<f32>, qw: Vec<f32>, ev: Vec<f32>, em: Vec<f32>, cs: Vec<f32>, vo: f32, t: f32, rot: Vec<(f32, f32)> }
impl Matter {
    fn new(sr: f32) -> Self { let h = || vec![0.0; 513]; let mut lp = [OnePole::default(); 3]; lp[0].set(220.0, sr); lp[1].set(12.0, sr); lp[2].set(900.0, sr); let mut rng = Rng(60913); let mut ph = [0.0; 16]; for q in &mut ph { *q = uni(&mut rng); }
        Self { ear: Ear::new(sr), mat: 0, cons: 0.6, tr: 0.0, gr: 0.4, vie: 0.5, wid: 0.5, st: Duo::new(1024), f: 180.0, ph, wk: [0.0; 16], bub: (0..18).map(|_| Bub { f: 0.0, ph: 0.0, g: 0.0, d: 0.0, up: 0.0 }).collect(), rng, lp, sv: Svf::default(), pw: h(), qw: h(), ev: h(), em: h(), cs: vec![], vo: 0.0, t: 0.0, rot: vec![(1.0, 0.0); 513] } }
    /// Un échantillon de matière brute à la hauteur `f`.
    #[inline] fn raw(&mut self, f: f32, re: f32, sr: f32) -> f32 {
        let nz = self.rng.next(); let g = self.gr; let v = self.vie * re; self.t += 1.0 / sr;
        let saw = |ph: &mut f32, f: f32| { let d = f / sr; *ph += d; if *ph >= 1.0 { *ph -= 1.0; } let t = *ph; let mut y = 2.0 * t - 1.0; if t < d { let q = t / d; y -= q + q - q * q - 1.0; } else if t > 1.0 - d { let q = (t - 1.0) / d; y -= q * q + q + q + 1.0; } y };
        match self.mat {
            0 => { let slip = self.lp[2].lp(nz) * (g * 2.6 + v * 1.4); let vib = 1.0 + 0.005 * sin1(self.t * 5.4) * (0.5 + v); let a = saw(&mut self.ph[0], f * vib * (1.0 + slip * 0.02)) + saw(&mut self.ph[1], f * vib * 1.0045) + saw(&mut self.ph[2], f * vib * 0.9955); a * (0.33 + slip * 0.35) + nz * (0.03 + 0.16 * g) }
            1 => { if uni(&mut self.rng) < (26.0 + 150.0 * v + 60.0 * g) / sr { let k = 1.0 + (uni(&mut self.rng).powi(2) * 13.0).floor(); let (a, b, u) = (uni(&mut self.rng), uni(&mut self.rng), uni(&mut self.rng)); if let Some(q) = self.bub.iter_mut().min_by(|x, y| x.g.total_cmp(&y.g)) { *q = Bub { f: f * k * (0.985 + 0.03 * a), ph: 0.0, g: 0.35 + 0.65 * b, d: (-1.0 / (sr * (0.012 + 0.07 * u / k.sqrt()))).exp(), up: 1.0 + (0.4 + 2.2 * g) * a / sr * 4.0 }; } }
                let mut y = 0.0; for q in &mut self.bub { if q.g > 1e-4 { q.ph += q.f / sr; q.ph -= q.ph.floor(); y += sin1(q.ph) * q.g; q.g *= q.d; q.f = (q.f * q.up).min(12000.0); } } y * 0.4 + nz * (0.012 + 0.05 * g) + saw(&mut self.ph[0], f) * 0.05 }
            2 => { let br = self.lp[0].lp(nz) * 5.0; let mut y = br * (0.5 + 0.6 * self.lp[1].lp(nz) * 20.0); if uni(&mut self.rng) < (90.0 + 700.0 * v + 500.0 * g) / sr { self.wk[0] = nz * nz * nz * 3.4; } self.wk[0] *= 0.82; y += self.wk[0] + saw(&mut self.ph[0], f) * 0.32 * (1.0 - g * 0.8); y + nz * 0.05 }
            3 => { const Q: [f32; 12] = [1.0, 2.0, 2.76, 4.07, 5.4, 6.81, 8.93, 11.34, 13.7, 17.2, 21.9, 27.4]; let mut y = 0.0; for (j, q) in Q.iter().enumerate() { let h = f * lerp((j + 1) as f32 * 1.6, *q, g); if h < sr * 0.42 { self.ph[j] += h / sr; self.ph[j] -= self.ph[j].floor(); y += sin1(self.ph[j]) * (0.6 + 0.4 * sin1(self.t * (0.7 + j as f32 * 0.37))) / (1.0 + j as f32 * 0.12); } } y * 0.25 + nz * (0.01 + 0.04 * v) }
            4 => { const Q: [f32; 9] = [1.0, 2.0, 3.0, 4.25, 6.63, 9.38, 12.7, 16.6, 21.0]; let mut y = 0.0; for (j, q) in Q.iter().enumerate() { for s in 0..2 { let i = j + s * 7; if i > 15 { continue; } let h = f * q * (1.0 + s as f32 * 0.0035 * (0.3 + g)); if h < sr * 0.42 { self.ph[i] += h / sr; self.ph[i] -= self.ph[i].floor(); y += sin1(self.ph[i]) / (1.0 + j as f32 * 0.2); } } } let rub = self.sv.run(nz).2; y * 0.22 + rub * (0.008 + 0.07 * g) }
            _ => { let mut y = 0.0; for j in 0..12 { if (self.rng.0 >> j) & 1023 == 0 { self.wk[j] = (self.wk[j] * 0.7 + self.rng.next() * 0.6).clamp(-1.0, 1.0); } let d = semi(self.wk[j] * (0.25 + 1.3 * g + v)); y += saw(&mut self.ph[j], f * d * if j % 4 == 3 { 2.0 } else { 1.0 }) * (0.65 + 0.35 * sin1(self.t * (19.0 + j as f32 * 1.7))); } y * 0.14 + nz * 0.02 }
        }
    }
}
impl Fx for Matter {
    fn set(&mut self, i: usize, v: f32) { match i { 0 => self.mat = v as usize, 1 => self.gr = v * 0.01, 2 => self.cons = v * 0.01, 3 => self.tr = v, 4 => self.vie = v * 0.01, _ => { self.wid = v * 0.01; for (k, q) in self.rot.iter_mut().enumerate() { let a = self.wid * 0.3 * (sin1(k as f32 * 0.071) + 0.6 * sin1(k as f32 * 0.183)); *q = (sin1(a + 0.25), sin1(a)); } } } }
    fn lat(&self) -> usize { 1024 }
    fn probe(&self) -> [f32; 2] { [self.vo, self.ear.react()] }
    fn run(&mut self, l: &mut [f32], r: &mut [f32], c: &Ctx) {
        let re = self.ear.react(); let kf = 1.0 - coef(14.0, c.sr); self.sv.set(6500.0, 0.7, c.sr); let kv = 1.0 - coef(10.0, c.sr);
        for i in 0..l.len() { let x = 0.5 * (l[i] + r[i]); self.ear.push(x); let tf = (self.ear.f * semi(self.tr)).clamp(30.0, 3000.0); self.f += (tf - self.f) * kf; self.vo += (if self.ear.v { 1.0 } else { 0.0 } - self.vo) * kv; let m = self.raw(self.f, re, c.sr);
            let (vo, cons, f, bin) = (self.vo, self.cons, self.f, c.sr / 1024.0); let Self { st, pw, qw, ev, em, cs, rot, ear, .. } = self;
            let (a, b) = st.run(x, m, |s| { for k in 0..513 { pw[k] = s[0][k] * s[0][k] + s[1][k] * s[1][k]; qw[k] = s[2][k] * s[2][k] + s[3][k] * s[3][k]; }
                blur(pw, ((ear.f / bin * 0.7) as usize).clamp(3, 14), cs, ev); blur(qw, ((f / bin * 0.8) as usize).clamp(4, 24), cs, em);
                for k in 0..513 { let g = (ev[k] / (em[k] + 1e-9)).sqrt().min(1e4); let (mut a, mut b) = (s[2][k] * g, s[3][k] * g); let hz = k as f32 * bin; let own = cons * (1.0 - vo) * ((hz - 1200.0) / 1800.0).clamp(0.0, 1.0); a = lerp(a, s[0][k], own); b = lerp(b, s[1][k], own); let (co, si) = rot[k]; s[0][k] = a * co - b * si; s[1][k] = a * si + b * co; s[2][k] = a * co + b * si; s[3][k] = b * co - a * si; } });
            l[i] = a; r[i] = b; }
    }
}

// ───────────── 5. Foule : plus tu forces, plus ils sont nombreux ─────────────
const NP: usize = 8;
struct Pers { ps: Psola, d: Delay, g: f32, lp: OnePole, tun: f32, frm: f32, dl: f32, pan: f32, ph: f32 }
struct Crowd { ear: Ear, v: Vec<Pers>, n: f32, ral: f32, div: f32, flou: f32, place: usize, wid: f32, lv: f32, hl: [Halo; 2], here: f32 }
impl Crowd { fn new(sr: f32) -> Self { let mut q = Rng(4721); let v = (0..NP).map(|i| { let mut lp = OnePole::default(); lp.set(3800.0 + 6000.0 * uni(&mut q), sr); let s = if i % 2 == 0 { 1.0 } else { -1.0 }; Pers { ps: Psola::new(sr), d: Delay::new(16384), g: 0.0, lp, tun: q.next(), frm: s * (0.35 + 0.65 * uni(&mut q)), dl: (i as f32 + uni(&mut q)) / NP as f32, pan: s * (0.25 + 0.75 * (i / 2) as f32 / 3.0), ph: uni(&mut q) } }).collect(); Self { ear: Ear::new(sr), v, n: 6.0, ral: 0.6, div: 0.6, flou: 60.0, place: 0, wid: 0.9, lv: 0.4, hl: [Halo::new(sr, 0.7, 0.55, 3500.0), Halo::new(sr, 2.6, 0.86, 4200.0)], here: 0.0 } } }
impl Fx for Crowd {
    fn set(&mut self, i: usize, v: f32) { match i { 0 => self.n = v, 1 => self.ral = v * 0.01, 2 => self.div = v * 0.01, 3 => self.flou = v, 4 => self.place = v as usize, 5 => self.wid = v * 0.01, _ => self.lv = lin(v) } }
    fn probe(&self) -> [f32; 2] { [self.here, self.ear.react()] }
    fn run(&mut self, l: &mut [f32], r: &mut [f32], c: &Ctx) {
        let n = self.n.round(); let re = self.ear.react(); let who = if self.ear.quiet as f32 > 0.6 * c.sr { 0.0 } else { n * lerp(1.0, (re * 1.35).min(1.0), self.ral) }; let (up, dn) = (1.0 - coef(160.0, c.sr), 1.0 - coef(700.0, c.sr)); self.here = self.v.iter().map(|q| q.g).sum(); let nm = 1.0 / n.sqrt();
        let set: Vec<(f32, f32, f32, f32, f32)> = self.v.iter_mut().map(|q| { q.ph += 0.31 * l.len() as f32 / c.sr; q.ph -= q.ph.floor(); let w = sin1(q.ph); let (a, b) = pan(q.pan * self.wid); (semi(self.div * (q.tun * 0.42 + 0.14 * w)), semi(self.div * q.frm * 3.6), ((4.0 + q.dl * self.flou + self.div * 3.0 * w).max(1.0)) * 0.001 * c.sr, a, b) }).collect();
        for i in 0..l.len() { let x = 0.5 * (l[i] + r[i]); self.ear.push(x); let (mut a, mut b) = (0.0, 0.0); let (f, v) = (self.ear.f, self.ear.v);
            for (j, q) in self.v.iter_mut().enumerate() { let t = (who - j as f32).clamp(0.0, 1.0); q.g += (t - q.g) * if t > q.g { up } else { dn }; if q.g < 1e-3 && t <= 0.0 { continue; } let s = set[j]; let y = q.ps.run(x, f, v, s.0, s.1); q.d.push(y); let y = q.d.read(s.2); let y = q.lp.lp(y) * q.g; a += y * s.3; b += y * s.4; }
            a *= nm; b *= nm; if self.place > 0 { let (p, q) = self.hl[self.place - 1].run(0.5 * (a + b)); let k = if self.place == 1 { 0.6 } else { 0.5 }; let d = if self.place == 1 { 0.75 } else { 0.55 }; a = a * d + p * k; b = b * d + q * k; }
            l[i] += a * self.lv * 1.6; r[i] += b * self.lv * 1.6; }
    }
}

// ───────────── 6. Boîte à consonnes : ta diction joue de la batterie ─────────────
/// Kick (Hz, durée), caisse (Hz, durée, bruit), charley (Hz, durée).
const DK: [[f32; 7]; 4] = [[48.0, 0.30, 185.0, 0.15, 0.8, 7500.0, 0.05], [92.0, 0.11, 430.0, 0.06, 0.15, 5200.0, 0.07], [61.0, 0.24, 337.0, 0.22, 0.45, 9000.0, 0.11], [55.0, 0.18, 220.0, 0.10, 0.9, 6000.0, 0.03]];
#[derive(Clone, Copy, Default)] struct Hit { k: u8, t: f32, v: f32, ph: f32, on: bool, due: f64 }
struct Conso { sr: f32, ear: Ear, sens: f32, kit: usize, q: usize, tun: f32, dec: f32, voix: f32, lv: f32, lo: OnePole, hi: Svf, mi: Svf, e: [Env; 3], us: [Env; 2], pk: [f32; 3], wait: i32, refr: i32, hit: [Hit; 8], w: usize, rng: Rng, hf: Svf, sn: Svf, last: f32, sib: f32, held: f32, flash: f32, pre: f32 }
impl Conso { fn new(sr: f32) -> Self { let mut e = [Env::default(); 3]; for q in &mut e { q.set(0.4, 9.0, sr); } let mut us = [Env::default(); 2]; us[0].set(14.0, 22.0, sr); us[1].set(14.0, 16.0, sr); let mut lo = OnePole::default(); lo.set(260.0, sr); let (mut hi, mut mi) = (Svf::default(), Svf::default()); hi.set(4800.0, 0.7, sr); mi.set(1900.0, 0.7, sr); Self { sr, ear: Ear::new(sr), sens: 0.6, kit: 0, q: 0, tun: 0.0, dec: 1.0, voix: 1.0, lv: 0.6, lo, hi, mi, e, us, pk: [0.0; 3], wait: 0, refr: 0, hit: [Hit::default(); 8], w: 0, rng: Rng(3371), hf: Svf::default(), sn: Svf::default(), last: -1.0, sib: 0.0, held: 0.0, flash: 0.0, pre: 0.0 } } }
impl Fx for Conso {
    fn set(&mut self, i: usize, v: f32) { match i { 0 => self.sens = v * 0.01, 1 => self.kit = v as usize, 2 => self.q = v as usize, 3 => self.tun = v, 4 => self.dec = v * 0.01, 5 => self.voix = v * 0.01, _ => self.lv = lin(v) } }
    fn probe(&self) -> [f32; 2] { [self.last, self.flash] }
    fn run(&mut self, l: &mut [f32], r: &mut [f32], c: &Ctx) {
        let k = DK[self.kit.min(3)]; let sr = self.sr; let tu = semi(self.tun); self.hf.set((k[5] * tu.sqrt()).min(14000.0), 0.9, sr); self.sn.set((1500.0 + k[2] * 3.0) * tu.sqrt(), 0.8, sr); let grid = [0.0, 0.125, 0.25, 0.5][self.q.min(3)]; let bs = c.bpm as f64 / 60.0 / sr as f64; self.flash *= 1.0 - (l.len() as f32 / (0.12 * sr)).min(1.0);
        let thr = lerp(3.4, 1.3, self.sens); let (fh, fl) = ((self.ear.avg * lerp(0.25, 0.012, self.sens)).max(0.001), (self.ear.avg * lerp(0.8, 0.08, self.sens)).max(0.003));
        for i in 0..l.len() { let x = 0.5 * (l[i] + r[i]); self.ear.push(x); let lo = self.lo.lp(x); let hi = self.hi.run(x).2; let mi = self.mi.run(x).1; let (a, b, d) = (self.e[0].run(lo.abs()), self.e[1].run(mi.abs()), self.e[2].run(hi.abs())); let u = a + b; let (sh, sl) = (self.us[0].run(d), self.us[1].run(u)); self.refr -= 1; let (ha, hb) = (d > sh * thr + fh, u > sl * thr + fl && self.sib < 0.06); let hit = ha || hb;
            if self.wait > 0 { self.wait -= 1; for (p, v) in self.pk.iter_mut().zip([a, b, d]) { *p = p.max(v); }
                if self.wait == 0 { let [a, b, d] = self.pk; let k = if d * 1.25 > (a + b) * 0.9 { 2u8 } else if a > (b + d) * 1.15 { 0 } else { 1 }; let v = (0.45 + 0.55 * (self.pre / (self.ear.avg * 1.6 + 1e-4)).min(1.0)).min(1.0); let bt = c.beat + i as f64 * bs; let due = if grid > 0.0 && c.playing { ((bt / grid - 0.12).ceil() * grid).max(bt) } else { bt }; self.w = (self.w + 1) & 7; self.hit[self.w] = Hit { k, t: 0.0, v, ph: 0.0, on: true, due }; self.last = k as f32; self.flash = 1.0; } else { self.pre = self.pre.max(u + d * 1.5); } }
            else if self.refr <= 0 && hit { self.wait = (if ha { 0.004 } else { 0.007 } * sr) as i32; self.refr = (0.085 * sr) as i32; self.pk = [a, b, d]; self.pre = u + d * 1.5; }
            // Un « s » tenu devient un charley ouvert.
            let hiss = self.last == 2.0 && d > (a + b) * 0.9 && d > self.ear.avg * 0.03 && !self.ear.v; self.held = if hiss { self.held + 1.0 / sr } else { 0.0 }; let st = if self.held > 0.045 { (d / (self.ear.avg + 1e-4)).min(0.7) } else { 0.0 }; self.sib += (st - self.sib) * if st > self.sib { 0.0008 } else { 0.0015 };
            let nz = self.rng.next(); let hn = self.hf.run(nz).2; let sn = self.sn.run(nz).1; let bt = c.beat + i as f64 * bs; let mut y = hn * self.sib * 0.5;
            for h in &mut self.hit { if !h.on || h.due > bt + 1e-9 && h.t == 0.0 && c.playing && grid > 0.0 { continue; } let t = h.t; h.t += 1.0 / sr; let at = (t * 2500.0).min(1.0);
                let (o, d) = match h.k { 0 => { let f = k[0] * tu * (1.0 + 3.4 * (-t * 42.0).exp()); h.ph += f / sr; h.ph -= h.ph.floor(); let d = (-t / (k[1] * self.dec * 0.5)).exp(); let m = if self.kit == 2 { sin1(h.ph * 2.76) * 0.4 * d } else { 0.0 }; ((sin1(h.ph) + m) * d * 0.95, d) }
                    1 => { h.ph += k[2] * tu / sr; h.ph -= h.ph.floor(); let d = (-t / (k[3] * self.dec * 0.5)).exp(); let tn = sin1(h.ph) + if self.kit == 2 { 0.6 * sin1(h.ph * 2.41) } else { 0.0 }; ((tn * (1.0 - k[4] * 0.6) * (-t / 0.05).exp().max(if self.kit == 2 { d } else { 0.0 }) + sn * k[4] * 2.0 * d) * 0.6, d) }
                    _ => { let d = (-t / (k[6] * self.dec)).exp(); (hn * d * 0.55, d) } };
                y += o * h.v * at; if d < 1e-3 { h.on = false; } }
            if self.kit == 3 { y = (y * 7.0).round() / 7.0; } let y = y * self.lv; l[i] = l[i] * self.voix + y; r[i] = r[i] * self.voix + y; }
    }
}

// ───────────── 7. Réplique : l'écho qui attend que tu aies fini ─────────────
/// Hauteur, formants, coupe-haut, coupe-bas, à l'envers.
const PERSO: [(f32, f32, f32, f32, bool); 6] = [(0.0, 0.0, 14000.0, 60.0, false), (-5.0, -3.0, 2600.0, 60.0, false), (7.0, 4.5, 14000.0, 160.0, false), (-10.0, -6.0, 7000.0, 40.0, false), (0.0, 0.0, 3200.0, 480.0, false), (0.0, 1.0, 8000.0, 120.0, true)];
struct Reply { ear: Ear, buf: Vec<f32>, w: i64, who: usize, wait: f32, sync: usize, max: f32, n: usize, far: f32, pol: bool, wid: f32, lv: f32, s0: i64, s1: i64, has: bool, k: usize, on: bool, armed: bool, hold: i64, pos: i64, g: f32, det: Detector, ps: Psola, v: bool, lp: Biquad, hp: Biquad, hl: Halo, was: bool, tail: f32, mots: [i64; 24], mi: usize, low: bool }
impl Fx for Reply {
    fn set(&mut self, i: usize, v: f32) { match i { 0 => self.who = v as usize, 1 => self.wait = v, 2 => self.sync = v as usize, 3 => self.max = v, 4 => self.n = v.round() as usize, 5 => self.far = v * 0.01, 6 => self.pol = v > 0.5, 7 => self.wid = v * 0.01, _ => self.lv = lin(v) } }
    fn probe(&self) -> [f32; 2] { [if self.on { 2.0 } else if self.ear.act { 1.0 } else { 0.0 }, if self.on && self.s1 > self.s0 { self.pos as f32 / (self.s1 - self.s0) as f32 } else { 0.0 }] }
    fn run(&mut self, l: &mut [f32], r: &mut [f32], c: &Ctx) {
        let m = self.buf.len() as i64 - 1; let wait = (self.wait * 0.001 * c.sr) as u32; let q = PERSO[self.who.min(5)]; let far = 1.0 - self.far * 0.5; let kk = self.k as f32; self.lp.set(Bq::Lp, (q.2 * far.powf(kk)).max(500.0), 0.7, 0.0, c.sr); self.hp.set(Bq::Hp, q.3, 0.7, 0.0, c.sr);
        let gk = db(-(2.0 + self.far * 7.0) * kk) * self.lv; let (pa, pb) = pan(self.wid * if self.k % 2 == 0 { -0.7 } else { 0.7 }); let wet = (0.12 + 0.2 * kk) * self.far * 1.6; let fade = 1.0 / (0.07 * c.sr); let bs = c.bpm as f64 / 60.0 / c.sr as f64; let edge = 0.012 * c.sr;
        for i in 0..l.len() { let x = 0.5 * (l[i] + r[i]); self.ear.push(x); self.buf[(self.w & m) as usize] = x; self.w += 1; let act = self.ear.act;
            if act && !self.was { if !self.has || self.ear.quiet == 0 && self.armed { self.s0 = self.w - (0.03 * c.sr) as i64; self.has = true; self.armed = false; self.hold = -1; } } self.was = act;
            if self.ear.lvl < self.ear.avg * 0.3 { self.low = true; } else if self.low && self.ear.lvl > self.ear.avg * 0.55 { self.low = false; self.mi = (self.mi + 1) % 24; self.mots[self.mi] = self.w - (0.025 * c.sr) as i64; }
            if act { self.s1 = self.w + (0.05 * c.sr) as i64; if self.on && self.pol { self.tail = 0.0; } }
            // Fin de phrase : après le silence demandé, la réponse part, au besoin sur le temps suivant.
            if !act && self.has && !self.armed && self.ear.quiet >= wait { self.armed = true; if self.s1 - self.s0 > (0.09 * c.sr) as i64 && !(self.on && !self.pol) { let lim = (self.max * c.sr) as i64; let from = self.s1 - lim; if self.s0 < from { self.s0 = self.mots.iter().copied().filter(|q| *q >= from && *q < self.s1 - (0.15 * c.sr) as i64).min().unwrap_or(from); } self.s0 = self.s0.max(self.w - m + 4096); self.k = 0; self.hold = 0; } }
            if self.hold >= 0 && !self.on { let go = if self.sync == 0 || !c.playing { self.hold == 0 } else { let g = if self.sync == 1 { 1.0 } else { 4.0 }; let b = (c.beat + i as f64 * bs) / g; (b.floor() > ((c.beat + i as f64 * bs) - bs).div_euclid(g).floor()) || (b - b.floor()) * g < bs }; if self.hold > 0 { self.hold -= 1; } if go { self.on = true; self.pos = 0; self.hold = -1; self.tail = 1.0; } }
            let mut y = 0.0; if self.on { let len = self.s1 - self.s0; if self.pos >= len || (self.tail == 0.0 && self.g < 1e-4) { let cut = self.tail == 0.0; self.on = false; self.pos = 0; if !cut && self.k + 1 < self.n { self.k += 1; self.hold = if self.sync == 0 { (wait as i64 / 2).max(1) } else { 0 }; } }
                else { let a = if q.4 { self.s1 - 1 - self.pos } else { self.s0 + self.pos }; let e = ((self.pos as f32 / edge).min(1.0)).min((len - self.pos) as f32 / edge).max(0.0); if a < self.w { y = self.buf[(a & m) as usize] * e; } self.pos += 1; } }
            self.g += (self.tail - self.g).clamp(-fade, fade); if self.det.push(y) { self.v = self.det.conf > 0.55 && self.det.level > 0.0008; }
            let y = self.ps.run(y, self.det.f0, self.v, semi(q.0), semi(q.1)) * self.g * gk; let y = self.hp.run(self.lp.run(y, 0), 0); let (p, o) = self.hl.run(y); l[i] += y * pa + p * wet; r[i] += y * pb + o * wet; }
    }
}

// ───────────── 8. Déjà-vu : l'écho par ressemblance ─────────────
const DF: usize = 22; const DH: usize = 1024;
#[derive(Clone, Copy, Default)] struct Head { pos: f64, rate: f64, t: f32, len: f32, g: f32, pan: f32, on: bool }
struct DejaVu { ear: Ear, buf: Vec<i16>, w: i64, mem: f32, res: f32, len: f32, tune: bool, haze: f32, wid: f32, lv: f32, fr: Vec<[f32; DF]>, en: Vec<f32>, nt: Vec<f32>, used: Vec<u32>, fi: i64, fft: Fft, re: Vec<f32>, im: Vec<f32>, win: Vec<f32>, map: Vec<(u8, u8)>, hd: [Head; 3], hi: usize, due: i32, since: f32, lp: [OnePole; 2], hl: Halo, score: f32, age: f32, tick: u32 }
impl DejaVu {
    fn new(sr: f32) -> Self { let n = 2048; let nf = (1 << 21) / DH; let map = (0..n / 2).map(|k| { let f = k as f32 * sr / n as f32; let c = if (110.0..2100.0).contains(&f) { (69.0 + 12.0 * (f / 440.0).log2()).round() as i32 % 12 } else { 255 }; let b = if f < 80.0 { 255 } else { ((f / 80.0).log2() * 1.27) as i32 }; (c as u8, if b < 10 { b as u8 } else { 255 }) }).collect();
        Self { ear: Ear::new(sr), buf: vec![0; 1 << 21], w: 0, mem: 20.0, res: 0.5, len: 900.0, tune: true, haze: 0.4, wid: 0.8, lv: 0.5, fr: vec![[0.0; DF]; nf], en: vec![0.0; nf], nt: vec![0.0; nf], used: vec![0; nf], fi: 0, fft: Fft::new(n), re: vec![0.0; n], im: vec![0.0; n], win: (0..n).map(|i| 0.5 - 0.5 * (std::f32::consts::TAU * i as f32 / n as f32).cos()).collect(), map, hd: [Head::default(); 3], hi: 0, due: -1, since: 9.0, lp: Default::default(), hl: Halo::new(sr, 1.6, 0.8, 3600.0), score: 0.0, age: 0.0, tick: 1 } }
    /// Portrait d'un instant : 12 notes et 10 zones de timbre, chacun normalisé.
    fn frame(&mut self) { let n = 2048; let m = self.buf.len() - 1; let mut e = 0.0; for k in 0..n { let v = self.buf[(self.w as usize + self.buf.len() - n + k) & m] as f32 / 32767.0; e += v * v; self.re[k] = v * self.win[k]; self.im[k] = 0.0; } self.fft.run(&mut self.re, &mut self.im, false); let mut f = [0.0f32; DF];
        for k in 2..n / 2 { let (c, b) = self.map[k]; let p = self.re[k] * self.re[k] + self.im[k] * self.im[k]; if c < 12 { f[c as usize] += p; } if b < 10 { f[12 + b as usize] += p; } }
        let mut s = 0.0; for v in &mut f[..12] { *v = v.sqrt(); s += *v * *v; } let s = 1.0 / (s.sqrt() + 1e-9); for v in &mut f[..12] { *v *= s; } let mut mean = 0.0; for v in &mut f[12..] { *v = log2f(*v + 1e-7); mean += *v; } mean *= 0.1; let mut s = 0.0; for v in &mut f[12..] { *v -= mean; s += *v * *v; } let s = 1.0 / (s.sqrt() + 1e-6); for v in &mut f[12..] { *v *= s; }
        let j = (self.fi as usize) % self.fr.len(); self.fr[j] = f; self.en[j] = (e / n as f32).sqrt(); self.nt[j] = if self.ear.v { self.ear.n } else { 0.0 }; self.used[j] = 0; self.fi += 1; }
    /// Cherche le moment passé qui ressemble le plus aux trois derniers portraits.
    fn recall(&mut self, sr: f32) { let nf = self.fr.len() as i64; let fps = sr / DH as f32; let gap = ((self.len * 0.001).max(0.9) * fps) as i64 + 3; let far = ((self.mem * fps) as i64).min(nf - 8); let now = self.fi - 1; let (mut best, mut bi) = (-1.0f32, -1i64); if now - gap < 4 { return; }
        for t in (now - far).max(3)..now - gap { let j = (t % nf) as usize; if self.en[j] < 0.0025 { continue; } let mut s = 0.0; for d in 0..3 { let (a, b) = (&self.fr[((now - d) % nf) as usize], &self.fr[((t - d) % nf) as usize]); let (mut p, mut q) = (0.0, 0.0); for i in 0..12 { p += a[i] * b[i]; } for i in 12..DF { q += a[i] * b[i]; } s += 0.5 * p + 0.5 * q; } s /= 3.0; if self.used[j] > 0 && self.tick - self.used[j] < 6 { s -= 0.25; } if s > best { best = s; bi = t; } }
        self.score = best.max(0.0); if bi < 0 || best < lerp(0.35, 0.985, self.res) { return; }
        for d in -12i64..=12 { let t = bi + d; if t >= 0 { self.used[(t % nf) as usize] = self.tick; } } self.tick += 1; self.age = (now - bi) as f32 / fps; let (jn, jb) = ((now % nf) as usize, (bi % nf) as usize); let rate = if self.tune && self.nt[jn] > 0.0 && self.nt[jb] > 0.0 { let mut d = self.nt[jn] - self.nt[jb]; while d > 6.0 { d -= 12.0; } while d < -6.0 { d += 12.0; } semi(d) } else { 1.0 };
        let g = (self.en[jn] / (self.en[jb] + 1e-6)).clamp(0.35, 2.8); self.hi = (self.hi + 1) % 3; for h in &mut self.hd { if h.on { h.len = h.len.min(h.t + 0.12 * sr); } } self.hd[self.hi] = Head { pos: (bi * DH as i64 + DH as i64) as f64, rate: rate as f64, t: 0.0, len: self.len * 0.001 * sr, g, pan: if self.hi % 2 == 0 { -0.75 } else { 0.75 }, on: true }; self.since = 0.0; }
}
impl Fx for DejaVu {
    fn set(&mut self, i: usize, v: f32) { match i { 0 => self.mem = v, 1 => self.res = v * 0.01, 2 => self.len = v, 3 => self.tune = v > 0.5, 4 => self.haze = v * 0.01, 5 => self.wid = v * 0.01, _ => self.lv = lin(v) } }
    fn probe(&self) -> [f32; 2] { [if self.hd.iter().any(|h| h.on) { self.age } else { 0.0 }, self.score] }
    fn run(&mut self, l: &mut [f32], r: &mut [f32], c: &Ctx) {
        let m = self.buf.len() as i64 - 1; for q in &mut self.lp { q.set(lerp(15000.0, 1500.0, self.haze.sqrt()), c.sr); } let hz = self.haze;
        for i in 0..l.len() { let x = 0.5 * (l[i] + r[i]); self.ear.push(x); self.buf[(self.w & m) as usize] = (x.clamp(-1.0, 1.0) * 32767.0) as i16; self.w += 1; self.since += 1.0 / c.sr;
            if self.w % DH as i64 == 0 { self.frame(); if self.due > 0 { self.due -= 1; if self.due == 0 { self.recall(c.sr); self.due = -1; } } else if self.due < 0 && self.ear.act && self.since > self.len * 0.0011 { self.due = 1; } }
            if self.ear.on && self.since > (self.len * 0.0005).min(0.5) && self.due != 1 { self.due = 3; }
            let (mut a, mut b) = (0.0, 0.0); for h in &mut self.hd { if !h.on { continue; } let k = h.pos.floor(); let f = (h.pos - k) as f32; let k = k as i64; if k + 3 >= self.w || k < self.w - m + 2 || k < 1 { h.on = false; continue; } let g = |o: i64| self.buf[((k + o) & m) as usize] as f32 / 32767.0; let y = cubic(g(-1), g(0), g(1), g(2), f); let u = h.t / h.len; let e = (h.t / (0.014 * c.sr)).min(1.0) * ((1.0 - u) / 0.45).clamp(0.0, 1.0); let (p, q) = pan(h.pan * self.wid); a += y * e * h.g * p; b += y * e * h.g * q; h.pos += h.rate; h.t += 1.0; if h.t >= h.len { h.on = false; } }
            a = self.lp[0].lp(a); b = self.lp[1].lp(b); let (p, q) = self.hl.run(0.5 * (a + b) * hz); l[i] += (a * (1.0 - hz * 0.45) + p * 0.55 * hz) * self.lv * 1.3; r[i] += (b * (1.0 - hz * 0.45) + q * 0.55 * hz) * self.lv * 1.3; }
    }
}

// ───────────── 9. Gravité : chaque attaque rebondit selon son poids ─────────────
#[derive(Clone, Copy, Default)] struct Ball { src: i64, t: f32, gap: f32, amp: f32, k: i32, dir: f32, mass: f32, on: bool }
#[derive(Clone, Copy, Default)] struct Gr { pos: f64, rate: f64, t: f32, len: f32, g: f32, a: f32, b: f32, lp: f32, z: f32, on: bool }
struct Gravity { ear: Ear, buf: Vec<f32>, w: i64, h: f32, sync: usize, reb: f32, grav: f32, poids: f32, size: f32, wid: f32, lv: f32, ball: [Ball; 8], bi: usize, gr: [Gr; 24], gi: usize, dir: f32, wt: i32, pk: f32, num: f32, m: f32 }
impl Fx for Gravity {
    fn set(&mut self, i: usize, v: f32) { match i { 0 => self.sync = v as usize, 1 => self.h = v, 2 => self.reb = v * 0.01, 3 => self.grav = v * 0.01, 4 => self.poids = v * 0.01, 5 => self.size = v, 6 => self.wid = v * 0.01, _ => self.lv = lin(v) } }
    fn probe(&self) -> [f32; 2] { [self.num, self.m] }
    fn run(&mut self, l: &mut [f32], r: &mut [f32], c: &Ctx) {
        let m = self.buf.len() as i64 - 1; let fall = if self.sync == 0 { self.h * 0.001 } else { [2.0, 1.0, 0.75, 0.5, 0.25][(self.sync - 1).min(4)] * 60.0 / c.bpm } * c.sr; let sz = self.size * 0.001 * c.sr; self.num = self.ball.iter().filter(|b| b.on).count() as f32;
        for i in 0..l.len() { let x = 0.5 * (l[i] + r[i]); self.ear.push(x); self.buf[(self.w & m) as usize] = x; self.w += 1;
            // La masse se pèse 12 ms après l'attaque : un son sombre est lourd, un son brillant est léger.
            if self.ear.on { self.wt = (0.012 * c.sr) as i32; self.pk = 0.0; } if self.wt > 0 { self.wt -= 1; self.pk = self.pk.max(self.ear.bright()); if self.wt == 0 { self.m = lerp(0.5, 1.0 - self.pk, self.poids); self.dir = -self.dir; self.bi = (self.bi + 1) & 7; let back = (0.014 * c.sr) as i64; self.ball[self.bi] = Ball { src: self.w - back, t: (fall * lerp(1.25, 0.8, self.m) - back as f32).max(1.0), gap: fall * lerp(1.25, 0.8, self.m), amp: 0.9, k: 1, dir: self.dir, mass: self.m, on: true }; } }
            for b in 0..8 { if !self.ball[b].on { continue; } self.ball[b].t -= 1.0; if self.ball[b].t > 0.0 { continue; } let q = self.ball[b]; let e = (self.reb * lerp(1.12, 0.86, q.mass)).clamp(0.1, 0.97); let st = -self.grav * 0.55 * (q.k - 1) as f32 - (q.mass - 0.5) * 5.0 * self.poids; let roll = (q.k as f32 * 0.28).min(1.0) * q.dir * self.wid; let (pa, pb) = pan(roll);
                self.gi = (self.gi + 1) % 24; let len = sz.min(q.gap * 0.95).max(0.012 * c.sr); self.gr[self.gi] = Gr { pos: q.src as f64, rate: semi(st.clamp(-24.0, 24.0)) as f64, t: 0.0, len, g: q.amp, a: pa, b: pb, lp: 1.0 - (-6.28 * (16000.0 * e.powi(q.k)).max(700.0) / c.sr).exp(), z: 0.0, on: true };
                let n = &mut self.ball[b]; n.k += 1; n.amp *= e; n.gap *= if self.grav >= 0.0 { e.powf(self.grav * 1.2) } else { (1.0 / e).powf(-self.grav * 0.8) }; n.t += n.gap; if n.amp < 0.012 || n.gap < 0.011 * c.sr || n.k > 28 || self.w - n.src > m - 48000 { n.on = false; } }
            let (mut a, mut b) = (0.0, 0.0); for g in &mut self.gr { if !g.on { continue; } let k = g.pos.floor(); let f = (g.pos - k) as f32; let k = k as i64; if k + 3 >= self.w { g.on = false; continue; } let at = |o: i64| self.buf[((k + o) & m) as usize]; let y = cubic(at(-1), at(0), at(1), at(2), f); let u = g.t / g.len; let e = (g.t / 48.0).min(1.0) * ((1.0 - u) / 0.6).clamp(0.0, 1.0); g.z = flush(g.z + g.lp * (y - g.z)); let y = g.z * e * g.g; a += y * g.a; b += y * g.b; g.pos += g.rate; g.t += 1.0; if g.t >= g.len { g.on = false; } }
            l[i] += a * self.lv; r[i] += b * self.lv; }
    }
}

// ───────────── 10. Traîne : seules les voyelles laissent une trace ─────────────
struct Trail { ear: Ear, st: Duo, dur: f32, pur: f32, acc: usize, mov: f32, ced: f32, ton: f32, wid: f32, lv: f32, mag: Vec<f32>, frq: Vec<f32>, pp: Vec<f32>, ph: Vec<f32>, rng: Rng, dk: f32, vo: f32 }
impl Trail { fn new(sr: f32) -> Self { let h = || vec![0.0; 1025]; Self { ear: Ear::new(sr), st: Duo::new(2048), dur: 3.0, pur: 0.8, acc: 0, mov: 0.3, ced: 0.4, ton: 0.0, wid: 0.9, lv: 0.4, mag: h(), frq: (0..1025).map(|k| k as f32).collect(), pp: h(), ph: h(), rng: Rng(91), dk: 1.0, vo: 0.0 } } }
impl Fx for Trail {
    fn set(&mut self, i: usize, v: f32) { match i { 0 => self.dur = v, 1 => self.pur = v * 0.01, 2 => self.acc = v as usize, 3 => self.mov = v * 0.01, 4 => self.ced = v * 0.01, 5 => self.ton = v, 6 => self.wid = v * 0.01, _ => self.lv = lin(v) } }
    fn probe(&self) -> [f32; 2] { [self.vo, self.mag.iter().fold(0.0, |a: f32, b| a.max(*b)) / 512.0] }
    fn run(&mut self, l: &mut [f32], r: &mut [f32], c: &Ctx) {
        let kv = 1.0 - coef(8.0, c.sr); let duck = 1.0 - self.ced * if self.ear.act { 0.35 + 0.6 * self.ear.react() } else { 0.0 }; let kd = 1.0 - coef(if duck < self.dk { 25.0 } else { 260.0 }, c.sr); let rate = [1.0, 2.0, 1.5, 0.5][self.acc.min(3)];
        for i in 0..l.len() { let x = 0.5 * (l[i] + r[i]); self.ear.push(x); self.vo += (if self.ear.v { 1.0 } else { 0.0 } - self.vo) * kv; self.dk += (duck - self.dk) * kd; let bin = c.sr / 2048.0;
            let Self { ear, st, dur, pur, mov, ton, wid, mag, frq, pp, ph, rng, vo, .. } = self; let dec = (-6.9 * 512.0 / c.sr / *dur).exp();
            let (a, b) = st.run(x, 0.0, |s| { use std::f32::consts::{PI, TAU}; let gate = lerp(1.0, *vo, *pur); let f0 = ear.f / bin; let comb = *pur * 5.0 * *vo;
                for k in 1..1024 { let (re, im) = (s[0][k], s[1][k]); let m = (re * re + im * im).sqrt(); let p = im.atan2(re); let mut d = p - pp[k] - TAU * k as f32 / 4.0; pp[k] = p; d -= TAU * (d / TAU).round(); let w = if comb > 0.01 { let c = 0.5 + 0.5 * sin1(k as f32 / f0 + 0.25); exp2f(comb * log2f(c.max(1e-3))) } else { 1.0 }; let n = m * gate * w; mag[k] *= dec; if n > mag[k] { mag[k] = n; frq[k] = k as f32 + d * 4.0 / TAU; } }
                for q in s.iter_mut() { q.fill(0.0); }
                // Chaque sommet emmène ses raies voisines : la note reste pleine, sans battement parasite, même transposée.
                let mut k = 1; while k < 1023 { while k < 1023 && !(mag[k] >= mag[k - 1] && mag[k] > mag[k + 1] && mag[k] > 1e-4) { k += 1; } if k >= 1023 { break; }
                    let mut a = k; while a > 1 && mag[a - 1] < mag[a] && k - a < 6 { a -= 1; } let mut b = k; while b < 1023 && mag[b + 1] <= mag[b] && mag[b + 1] > 0.0 && b - k < 6 { b += 1; }
                    ph[k] += TAU * frq[k] * rate / 4.0 + rng.next() * *mov * 1.1; ph[k] -= TAU * (ph[k] / TAU).floor(); let hz = k as f32 * bin; let g0 = exp2f(*ton * 0.166 * (hz * rate / 1000.0).max(0.05).log2().clamp(-3.0, 3.5)); let sh = (k as f32 * rate).round() as i32 - k as i32; let w = *wid * PI * 0.5 * sin1(k as f32 * 0.137);
                    for q in a..=b { let j = q as i32 + sh; if !(1..1024).contains(&j) { continue; } let j = j as usize; let g = mag[q] * g0; let o = if (q as i32 - k as i32) & 1 == 0 { 0.0 } else { 0.5 }; let (l0, r0) = ((ph[k] - w) / TAU + o, (ph[k] + w) / TAU + o); s[0][j] += g * sin1(l0 + 0.25); s[1][j] += g * sin1(l0); s[2][j] += g * sin1(r0 + 0.25); s[3][j] += g * sin1(r0); }
                    k = b.max(k + 1); } });
            let g = self.lv * self.dk * 0.9; l[i] += a * g; r[i] += b * g; }
    }
}

// ───────────── 11. Orbites : chaque harmonique tourne à sa vitesse ─────────────
struct Orbits { ear: Ear, st: Duo, rt: Rate, sp: f32, kep: f32, lo: f32, suit: f32, mode: usize, ph: f32, dl: [Delay; 2], f: f32 }
impl Fx for Orbits {
    fn set(&mut self, i: usize, v: f32) { match i { 0 => self.rt.hz = v, 1 => self.rt.sync = v as usize, 2 => self.sp = v * 0.01, 3 => self.kep = v * 0.01, 4 => self.lo = v, 5 => self.suit = v * 0.01, _ => self.mode = v as usize } }
    fn lat(&self) -> usize { 2048 }
    fn probe(&self) -> [f32; 2] { [self.ph, self.f] }
    fn run(&mut self, l: &mut [f32], r: &mut [f32], c: &Ctx) {
        let hz = self.rt.hz(c); let re = self.ear.react(); let k = 1.0 - coef(60.0, c.sr);
        for i in 0..l.len() { let (a, b) = (l[i], r[i]); let x = 0.5 * (a + b); self.ear.push(x); self.f += (self.ear.f - self.f) * k; self.ph += hz * (1.0 + self.suit * (re * 3.0 - 0.6)).max(0.1) / c.sr; if self.ph >= 4096.0 { self.ph -= 4096.0; } self.dl[0].push(a); self.dl[1].push(b); let bin = c.sr / 2048.0;
            let Self { st, sp, kep, lo, mode, ph, f, .. } = self; let (s, _) = st.run(x, 0.0, |s| { for k in 1..1024 { let hz = k as f32 * bin; let h = if *mode == 0 { (hz / f.max(50.0)).round().max(1.0) } else { ((hz / 60.0).max(1.0).log2() * 3.0).floor() + 1.0 };
                // Troisième loi de Kepler : plus l'orbite est lointaine, plus elle est lente. L'angle de départ est propre à chaque corps.
                let v = h.powf(-1.5 * *kep); let open = ((hz - *lo) / (*lo * 0.8 + 1.0)).clamp(0.0, 1.0); let p = sin1(*ph * v + h * 0.381_966) * *sp * open; s[0][k] *= p; s[1][k] *= p; } s[0][0] = 0.0; s[0][1024] = 0.0; });
            // Gauche + droite redonne exactement le son d'origine : rien ne disparaît en mono.
            l[i] = self.dl[0].at(2048) + s; r[i] = self.dl[1].at(2048) - s; }
    }
}

// ───────────── 12. Sympathie : des cordes qui apprennent l'accord ─────────────
struct Cord { d: Delay, lp: OnePole, n: f32, want: f32, g: f32, pan: f32, dc: OnePole }
struct Sympathy { ear: Ear, sc: bool, n: usize, dec: f32, mem: f32, oct: f32, bril: f32, wid: f32, lv: f32, ch: Vec<Cord>, buf: Vec<f32>, w: usize, fft: Fft, re: Vec<f32>, im: Vec<f32>, win: Vec<f32>, pc: [f32; 12], hp: OnePole, env: Env, seen: u16 }
impl Sympathy {
    fn new(sr: f32) -> Self { let n = 4096; let mut hp = OnePole::default(); hp.set(180.0, sr); let mut env = Env::default(); env.set(1.0, 160.0, sr); Self { ear: Ear::new(sr), sc: false, n: 6, dec: 3.5, mem: 2.0, oct: 0.0, bril: 0.5, wid: 0.8, lv: 0.5, ch: (0..12).map(|i| { let mut dc = OnePole::default(); dc.set(20.0, sr); Cord { d: Delay::new(2048), lp: OnePole::default(), n: 0.0, want: 0.0, g: 0.0, pan: if i % 2 == 0 { -1.0 } else { 1.0 } * (0.2 + 0.8 * (i / 2) as f32 / 5.0), dc } }).collect(), buf: vec![0.0; n], w: 0, fft: Fft::new(n), re: vec![0.0; n], im: vec![0.0; n], win: (0..n).map(|i| 0.5 - 0.5 * (std::f32::consts::TAU * i as f32 / n as f32).cos()).collect(), pc: [0.0; 12], hp, env, seen: 0 } }
    /// Relève les notes entendues et réaccorde les cordes sur les plus présentes.
    fn learn(&mut self, sr: f32) { let n = 4096; let mut e = 0.0; for k in 0..n { let v = self.buf[(self.w + k) & (n - 1)]; e += v * v; self.re[k] = v * self.win[k]; self.im[k] = 0.0; } let f = (-(1024.0 / sr) / self.mem.max(0.05)).exp(); if (e / n as f32).sqrt() < 0.0015 { return; } self.fft.run(&mut self.re, &mut self.im, false); let mg: Vec<f32> = (0..600).map(|k| (self.re[k] * self.re[k] + self.im[k] * self.im[k]).sqrt()).collect(); let top = mg.iter().fold(0.0f32, |a, b| a.max(*b)); let mut now = [0.0f32; 12];
        for k in 8..590 { let (a, b, c) = (mg[k - 1], mg[k], mg[k + 1]); if b < top * 0.06 || b < a || b < c { continue; } let (a, b, c) = (log2f(a + 1e-9), log2f(b + 1e-9), log2f(c + 1e-9)); let q = 0.5 * (a - c) / (a - 2.0 * b + c).min(-1e-6); let fr = (k as f32 + q) * sr / n as f32; if fr > 2200.0 { break; } let nt = 69.0 + 12.0 * log2f(fr / 440.0); if (nt - nt.round()).abs() > 0.42 { continue; } let pc = (nt.round() as i32).rem_euclid(12) as usize; now[pc] += mg[k] / (1.0 + fr / 700.0); }
        let s: f32 = now.iter().sum::<f32>().max(1e-9); for i in 0..12 { self.pc[i] = self.pc[i] * f + now[i] / s * (1.0 - f); }
        let mx = self.pc.iter().fold(0.0f32, |a, b| a.max(*b)); let mut o: Vec<usize> = (0..12).filter(|i| self.pc[*i] > mx * 0.3).collect(); o.sort_by(|a, b| self.pc[*b].total_cmp(&self.pc[*a])); o.truncate(4); if o.is_empty() || mx <= 0.0 { return; } o.sort(); self.seen = o.iter().fold(0, |a, b| a | 1 << b); let root = 48.0 + self.oct.round() * 12.0; for (i, q) in self.ch.iter_mut().enumerate() { q.want = root + o[i % o.len()] as f32 + 12.0 * (i / o.len()) as f32; while q.want > 96.0 { q.want -= 12.0; } } }
}
impl Fx for Sympathy {
    fn set(&mut self, i: usize, v: f32) { match i { 0 => self.sc = v > 0.5, 1 => self.n = v.round() as usize, 2 => self.dec = v, 3 => self.mem = v, 4 => self.oct = v, 5 => self.bril = v * 0.01, 6 => self.wid = v * 0.01, _ => self.lv = lin(v) } }
    fn probe(&self) -> [f32; 2] { [self.seen as f32, self.env.y] }
    fn run(&mut self, l: &mut [f32], r: &mut [f32], c: &Ctx) {
        let hc = 900.0 * (14.0f32).powf(self.bril); let set: Vec<(f32, f32, f32, f32, f32)> = self.ch.iter_mut().map(|q| { q.lp.set(hc.max(440.0 * semi(q.n - 69.0) * 2.0), c.sr); let f = 440.0 * semi(q.n - 69.0); let w = (f / hc.max(f * 2.0)).min(0.5); let (a, b) = pan(q.pan * self.wid); (c.sr / f, exp2f(-9.97 / (f * self.dec)), a, b, w) }).collect(); let up = 1.0 / (0.05 * c.sr); let nm = 1.0 / (self.n as f32).sqrt();
        for i in 0..l.len() { let x = 0.5 * (l[i] + r[i]); self.ear.push(x); let h = match (self.sc, c.sc) { (true, Some((a, b))) => 0.5 * (a[i] + b[i]), _ => x }; self.buf[self.w] = h; self.w = (self.w + 1) & 4095; if self.w & 1023 == 0 { self.learn(c.sr); }
            let ex = self.hp.hp(x); let (mut a, mut b) = (0.0, 0.0); for (j, q) in self.ch.iter_mut().enumerate() { let play = j < self.n; if !play && q.g <= 0.0 { continue; } let s = set[j];
                // Une corde qui change de note s'étouffe d'abord, puis se retend : aucun clic, aucun glissement faux.
                let ok = play && q.want > 0.0 && q.n == q.want; q.g = (q.g + if ok { up } else { -up }).clamp(0.0, 1.0); if q.g <= 0.0 { if play && q.want > 0.0 && q.n != q.want { q.n = q.want; q.d.clear(); q.lp.z = 0.0; q.dc.z = 0.0; } continue; } let y = q.d.read((s.0 - 1.5 - s.4 * 0.9).max(2.0)); let y = q.lp.lp(y); let y = q.dc.hp(y); q.d.push(flush(ex * (1.0 - s.1).sqrt().sqrt() * 4.5 + y * s.1 * (0.9 + 0.1 * q.g))); a += y * q.g * s.2; b += y * q.g * s.3; }
            a *= nm; b *= nm; let e = self.env.run(a.abs().max(b.abs())); let cap = (self.ear.avg * 1.3).max(0.02); let g = if e > cap { cap / e } else { 1.0 } * self.lv * 2.0; l[i] += a * g; r[i] += b * g; }
    }
}

// ───────────── Catalogue ─────────────
pub(super) fn add_all(add: &mut dyn FnMut(&'static str, &'static str, &'static str, &'static str, f32, Vec<P>, fn(f32) -> Bx)) {
    let pc = |k, fr, en, d: f32| p(k, fr, en, 0.0, 100.0, d, "%", LIN);
    add("effort", "neo", "Gorge", "Vocal effort", 100.0, vec![p("eff", "Effort", "Effort", -100.0, 100.0, 45.0, "%", LIN), pc("rasp", "Rocaille", "Rasp", 20.0), pc("air", "Souffle", "Breath", 0.0), pc("suit", "Réaction", "Reaction", 40.0)], |s| Box::new(Gorge::new(s)));
    add("stage", "neo", "Théâtre", "Stage", 100.0, vec![p("mel", "Intonation", "Intonation", 0.0, 300.0, 180.0, "%", LIN), p("fall", "Fin de phrase", "Phrase ending", -100.0, 100.0, 0.0, "%", LIN), pc("trem", "Tremblement", "Trembling", 0.0), p("dyn", "Contraste", "Contrast", -100.0, 100.0, 20.0, "%", LIN), p("mem", "Mémoire", "Memory", 0.3, 8.0, 2.0, "s", LOG)], |s| Box::new(Stage { ear: Ear::new(s), ps: Psola::new(s), mel: 1.8, pente: 0.0, trem: 0.0, dyn_: 0.2, mem: 2.0, base: 57.0, init: false, s: 0.0, tp: 0.0, ph: 0.0, rng: Rng(717), jr: 0.0, gd: Delay::new(4096), g: 1.0 }));
    add("chimera", "neo", "Chimère", "Chimera", 100.0, vec![sel("cast", "Personnages", "Cast", "Duo|Famille|Créatures|Machines|Dessin animé", 1.0), sel("when", "Change à", "Switch on", "Syllabe|Phrase|Temps|Intensité", 0.0), sel("order", "Ordre", "Order", "Tour à tour|Au hasard", 0.0), p("gap", "Écart", "Distance", 0.0, 150.0, 100.0, "%", LIN), p("morph", "Fondu", "Morph", 2.0, 500.0, 25.0, "ms", LOG), wid_p(35.0)], |s| Box::new(Chimera { ear: Ear::new(s), ps: Psola::new(s), cast: 1, when: 0, rnd: false, gap: 1.0, mor: 25.0, wid: 0.35, i: 0, last: 0, pv: false, since: 1.0, cur: [0.0; 4], fx: 0.0, rng: Rng(2203), hs: OnePole::default(), pk: 0.0, dip: true }));
    add("matter", "neo", "Matière", "Matter", 100.0, vec![sel("mat", "Matière", "Material", MATS, 0.0), pc("grain", "Rugosité", "Roughness", 40.0), pc("cons", "Consonnes", "Consonants", 70.0), p("tr", "Hauteur", "Pitch", -24.0, 24.0, 0.0, "dt", LIN), pc("vie", "Réaction", "Reaction", 60.0), wid_p(50.0)], |s| Box::new(Matter::new(s)));
    add("crowd", "neo", "Foule", "Rally", 100.0, vec![p("n", "Personnes", "People", 1.0, 8.0, 6.0, "midi", LIN), pc("rally", "Ralliement", "Rally", 60.0), pc("div", "Diversité", "Diversity", 60.0), p("loose", "Décalage", "Looseness", 0.0, 280.0, 70.0, "ms", LIN), sel("place", "Lieu", "Place", "Studio|Rue|Stade", 0.0), wid_p(90.0), lvl_p(-5.0)], |s| Box::new(Crowd::new(s)));
    add("conso", "neo", "Boîte à consonnes", "Consonant box", 100.0, vec![pc("sens", "Sensibilité", "Sensitivity", 70.0), sel("kit", "Sons", "Sounds", "Électro|Bois|Métal|8 bits", 0.0), sel("q", "Calage", "Snap", "Libre|1/32|1/16|1/8", 0.0), p("tune", "Hauteur", "Pitch", -12.0, 12.0, 0.0, "dt", LIN), p("dec", "Durée", "Length", 25.0, 300.0, 100.0, "%", LIN), pc("voice", "Voix", "Voice", 85.0), lvl_p(-6.0)], |s| Box::new(Conso::new(s)));
    add("reply", "neo", "Réplique", "Reply", 100.0, vec![sel("who", "Personnage", "Character", "Double|Ombre|Enfant|Géant|Radio|À l'envers", 1.0), p("wait", "Patience", "Patience", 60.0, 2000.0, 220.0, "ms", LOG), sel("sync", "Départ", "Start", "Libre|Au temps|À la mesure", 0.0), p("max", "Longueur", "Length", 0.2, 8.0, 2.0, "s", LOG), p("n", "Répliques", "Replies", 1.0, 5.0, 2.0, "midi", LIN), pc("far", "Éloignement", "Distance", 45.0), tog("pol", "Politesse", "Politeness", 1.0), wid_p(60.0), lvl_p(-6.0)], |s| Box::new(Reply { ear: Ear::new(s), buf: vec![0.0; 1 << 19], w: 0, who: 1, wait: 220.0, sync: 0, max: 2.0, n: 2, far: 0.45, pol: true, wid: 0.6, lv: 0.5, s0: 0, s1: 0, has: false, k: 0, on: false, armed: true, hold: -1, pos: 0, g: 0.0, det: Detector::new(s), ps: Psola::new(s), v: false, lp: Biquad::default(), hp: Biquad::default(), hl: Halo::new(s, 1.5, 0.75, 3800.0), was: false, tail: 0.0, mots: [-1; 24], mi: 0, low: true }));
    add("dejavu", "neo", "Déjà-vu", "Déjà vu", 100.0, vec![p("mem", "Mémoire", "Memory", 3.0, 40.0, 24.0, "s", LOG), pc("res", "Ressemblance", "Resemblance", 50.0), p("len", "Durée", "Length", 120.0, 4000.0, 900.0, "ms", LOG), tog("tune", "Accordé", "In tune", 1.0), pc("haze", "Brume", "Haze", 35.0), wid_p(80.0), lvl_p(-7.0)], |s| Box::new(DejaVu::new(s)));
    add("gravity", "neo", "Gravité", "Free fall", 100.0, vec![sel("sync", "Rythme", "Rhythm", "Libre|1/2|1/4|1/8.|1/8|1/16", 0.0), p("h", "Chute", "Drop", 40.0, 1500.0, 260.0, "ms", LOG), p("reb", "Élasticité", "Bounciness", 20.0, 96.0, 74.0, "%", LIN), p("grav", "Gravité", "Gravity", -100.0, 100.0, 65.0, "%", LIN), pc("mass", "Poids", "Weight", 60.0), p("size", "Grain", "Grain", 25.0, 600.0, 160.0, "ms", LOG), wid_p(70.0), lvl_p(-6.0)], |s| Box::new(Gravity { ear: Ear::new(s), buf: vec![0.0; 1 << 19], w: 0, h: 260.0, sync: 0, reb: 0.74, grav: 0.65, poids: 0.6, size: 160.0, wid: 0.7, lv: 0.5, ball: [Ball::default(); 8], bi: 0, gr: [Gr::default(); 24], gi: 0, dir: 1.0, wt: 0, pk: 0.0, num: 0.0, m: 0.5 }));
    add("trail", "neo", "Traîne", "Vowel trail", 100.0, vec![p("dur", "Durée", "Length", 0.2, 20.0, 3.5, "s", LOG), pc("pure", "Voyelles", "Vowels", 85.0), sel("acc", "Note", "Note", "Unisson|Octave haute|Quinte|Octave basse", 0.0), pc("move", "Mouvement", "Movement", 25.0), pc("yield", "Recul", "Ducking", 45.0), p("tone", "Couleur", "Tone", -12.0, 12.0, -2.0, "dB", LIN), wid_p(90.0), lvl_p(-8.0)], |s| Box::new(Trail::new(s)));
    let mut o = rate_ps(0.18, 4.0).to_vec(); o.extend([pc("sp", "Écart", "Spread", 75.0), pc("kep", "Kepler", "Kepler", 40.0), p("lo", "Graves fixes", "Fixed lows", 40.0, 800.0, 180.0, "Hz", LOG), pc("suit", "Réaction", "Reaction", 25.0), sel("mode", "Corps", "Bodies", "Harmoniques|Bandes", 0.0)]);
    add("orbits", "neo", "Orbites", "Orbits", 100.0, o, |s| Box::new(Orbits { ear: Ear::new(s), st: Duo::new(2048), rt: Rate::new(), sp: 0.75, kep: 0.4, lo: 180.0, suit: 0.25, mode: 0, ph: 0.0, dl: [Delay::new(4096), Delay::new(4096)], f: 200.0 }));
    add("sympathy", "neo", "Sympathie", "Sympathy", 100.0, vec![sel("src", "Écoute", "Listens to", "Ce son|Piste sidechain", 0.0), p("n", "Cordes", "Strings", 2.0, 12.0, 7.0, "midi", LIN), p("dec", "Résonance", "Ring", 0.2, 12.0, 3.0, "s", LOG), p("mem", "Mémoire", "Memory", 0.1, 10.0, 1.2, "s", LOG), p("oct", "Octave", "Octave", -1.0, 2.0, 0.0, "midi", LIN), pc("bril", "Brillance", "Brightness", 50.0), wid_p(80.0), lvl_p(-6.0)], |s| Box::new(Sympathy::new(s)));
}

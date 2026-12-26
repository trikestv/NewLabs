//! Synthé réglable : deux oscillateurs à tables d'ondes, unisson, sous-oscillateur, bruit, filtre et enveloppes, LFO.
//! Les ondes sont des cycles de la banque libre AKWF (CC0), rangés par `tools/build_waves.py`.
use crate::dsp::*; use std::cell::RefCell; use std::rc::Rc;
const RAW: &[u8] = include_bytes!("ondes.bin"); pub const WAVES: usize = 24; const N: usize = 2048; const LV: [usize; 9] = [256, 128, 64, 32, 16, 8, 4, 2, 1];
type Wave = Vec<Vec<f32>>;
thread_local! { static TB: RefCell<Vec<Option<Rc<Wave>>>> = RefCell::new(vec![None; WAVES]); }
/// Une version par octave, chacune sans les harmoniques qui se replieraient.
fn build(w: usize) -> Wave {
    let s: Vec<f32> = (0..600).map(|i| i16::from_le_bytes([RAW[(w * 600 + i) * 2], RAW[(w * 600 + i) * 2 + 1]]) as f32 / 32768.0).collect(); let cs: Vec<(f32, f32)> = (0..N).map(|i| { let a = i as f32 / N as f32 * std::f32::consts::TAU; (a.cos(), a.sin()) }).collect(); let c6: Vec<(f32, f32)> = (0..600).map(|i| { let a = i as f32 / 600.0 * std::f32::consts::TAU; (a.cos(), a.sin()) }).collect();
    let h: Vec<(f32, f32)> = (0..=256usize).map(|k| { let (mut a, mut b) = (0.0, 0.0); for (i, x) in s.iter().enumerate() { let q = c6[i * k % 600]; a += x * q.0; b += x * q.1; } (a / 300.0, b / 300.0) }).collect();
    let mut acc = vec![0f32; N]; let mut o: Wave = vec![vec![]; LV.len()]; let mut done = 0; for l in (0..LV.len()).rev() { for k in done + 1..=LV[l] { let g = h[k]; if g.0.abs() + g.1.abs() < 1e-6 { continue; } for (i, y) in acc.iter_mut().enumerate() { let q = cs[i * k % N]; *y += g.0 * q.0 + g.1 * q.1; } } done = LV[l]; o[l] = acc.clone(); }
    let e = (o[0].iter().map(|x| x * x).sum::<f32>() / N as f32).sqrt().max(1e-4); for t in o.iter_mut() { for x in t.iter_mut() { *x *= 0.5 / e; } let a = t[0]; t.push(a); } o
}
fn wave(w: usize) -> Rc<Wave> { let w = w.min(WAVES - 1); TB.with(|t| t.borrow_mut()[w].get_or_insert_with(|| Rc::new(build(w))).clone()) }
/// Réglages propres au synthé, après les 13 communs à tous les instruments.
pub const LP: [(&str, &str, &str, f32, f32, &str, u8); 14] = [("wa", "Onde A", "Wave A", 0.0, 23.0, "", 0), ("wb", "Onde B", "Wave B", 0.0, 23.0, "", 0), ("mix", "Mélange A/B", "A/B mix", 0.0, 100.0, "%", 0), ("semi", "Demi-tons B", "B semitones", -24.0, 24.0, "dt", 0), ("fine", "Accord fin B", "B fine tune", -50.0, 50.0, "cents", 0), ("uni", "Voix d’unisson", "Unison voices", 1.0, 7.0, "", 0), ("wid", "Largeur", "Width", 0.0, 100.0, "%", 0), ("sub", "Sous-octave", "Sub", 0.0, 100.0, "%", 0), ("noi", "Bruit", "Noise", 0.0, 100.0, "%", 0), ("rate", "Vitesse LFO", "LFO rate", 0.05, 20.0, "Hz", 1), ("lcut", "LFO vers filtre", "LFO to filter", 0.0, 100.0, "%", 0), ("lmix", "LFO vers mélange", "LFO to mix", 0.0, 100.0, "%", 0), ("ft", "Type de filtre", "Filter type", 0.0, 2.0, "", 0), ("fat", "Attaque filtre", "Filter attack", 0.0, 3000.0, "ms", 0)];
pub const LD: [f32; 14] = [0.0, 1.0, 35.0, 0.0, 4.0, 3.0, 60.0, 20.0, 0.0, 2.0, 0.0, 0.0, 0.0, 0.0];
struct V { n: u8, vel: f32, ph: [[f32; 7]; 2], sb: f32, amp: f32, st: u8, fe: f32, fup: bool, t: f32, gl: f32, held: bool, sus: bool, age: u32, f: [Svf; 2] }
pub struct Lab { v: Vec<V>, ped: bool, clock: u32, rng: Rng, lfo: f32, vl: f32, t: [Option<(usize, Rc<Wave>)>; 2], last: f32 }
impl Lab {
    pub fn new() -> Self { Self { v: Vec::with_capacity(20), ped: false, clock: 0, rng: Rng(0xAB1E), lfo: 0.0, vl: 0.0, t: [None, None], last: -1.0 } }
    pub fn on(&mut self, n: u8, vel: f32, p: &[f32; 27]) {
        self.clock += 1; let g = p[9] > 0.5; if g { if let Some(v) = self.v.iter_mut().filter(|v| v.held).max_by_key(|v| v.age) { v.gl += v.n as f32 - n as f32; v.n = n; v.vel = vel; self.last = n as f32; return; } }
        for v in self.v.iter_mut() { if v.n == n && v.st < 4 { v.st = 4; v.held = false; v.sus = false; } } while self.v.len() >= 16 { if let Some(i) = self.v.iter().enumerate().min_by_key(|(_, v)| (v.held, v.age)).map(|q| q.0) { self.v.swap_remove(i); } }
        let mut ph = [[0.0; 7]; 2]; for a in ph.iter_mut() { for x in a.iter_mut() { *x = self.rng.next() * 0.5 + 0.5; } } if p[18] < 1.5 { ph = [[0.0; 7]; 2]; }
        self.v.push(V { n, vel, ph, sb: 0.0, amp: 0.0, st: 1, fe: if p[26] < 1.0 { 1.0 } else { 0.0 }, fup: p[26] >= 1.0, t: 0.0, gl: 0.0, held: true, sus: false, age: self.clock, f: Default::default() }); self.last = n as f32;
    }
    pub fn off(&mut self, n: u8) { let ped = self.ped; for v in self.v.iter_mut() { if v.held && v.n == n { v.held = false; if ped { v.sus = true; } else { v.st = 4; } } } }
    pub fn all_off(&mut self) { for v in self.v.iter_mut() { v.held = false; v.sus = false; v.st = 4; } }
    pub fn pedal(&mut self, on: bool) { self.ped = on; if !on { for v in self.v.iter_mut() { if v.sus { v.sus = false; v.st = 4; } } } }
    pub fn kill(&mut self) { self.v.clear(); }
    pub fn play(&mut self, l: &mut [f32], r: &mut [f32], sr: f32, p: &[f32; 27], bend: f32) {
        for k in 0..2 { let w = p[13 + k].round().max(0.0) as usize; if self.t[k].as_ref().map_or(true, |q| q.0 != w) { self.t[k] = Some((w, wave(w))); } } if self.v.is_empty() { self.lfo = (self.lfo + p[22] / sr * l.len() as f32).fract(); return; }
        let (ta, tb) = (self.t[0].as_ref().unwrap().1.clone(), self.t[1].as_ref().unwrap().1.clone()); let ca = 1.0 - coef(p[0] * 0.35, sr); let cd = coef(p[1] * 0.35, sr); let cr = coef(p[3] * 0.3, sr); let cf = coef(p[1] * 0.3, sr); let up = 1.0 / (p[26].max(1.0) * 0.001 * sr); let gl = coef(p[9] * 0.3, sr); let sus = p[2] * 0.01; let u = p[18].round().clamp(1.0, 7.0) as usize; let g = db(p[11]) * 0.62 / (u as f32).sqrt(); let dg = db(p[8] * 0.45); let dm = 1.0 / (1.0 + p[8] * 0.045);
        let wid = p[19] * 0.01; let pans: Vec<(f32, f32, f32)> = (0..u).map(|k| { let x = if u == 1 { 0.0 } else { k as f32 / (u - 1) as f32 * 2.0 - 1.0 }; let q = x * wid * if k % 2 == 0 { 1.0 } else { -1.0 }; ((0.5 * (1.0 - q)).sqrt() * 1.414, (0.5 * (1.0 + q)).sqrt() * 1.414, x) }).collect(); let (sub, noi) = (p[20] * 0.012, p[21] * 0.006); let ft = p[25].round() as i32; let (l0, v0) = (self.lfo, self.vl);
        for v in self.v.iter_mut() { let (mut lf, mut vl) = (l0, v0); let mut inc = [[0f32; 7]; 2]; let mut si = 0.0; let mut lv = [0usize; 2]; let mut mx = 0.0;
            for i in 0..l.len() {
                if i % 16 == 0 { let lo = sin1(lf); let vb = sin1(vl) * p[10] * 0.004 * (v.t * 2.0).min(1.0); let base = v.n as f32 + v.gl + vb + bend; for o in 0..2 { let f = 440.0 * exp2f((base - 69.0 + if o == 1 { p[16].round() + p[17] * 0.01 } else { 0.0 }) / 12.0); for k in 0..u { inc[o][k] = f * exp2f(pans[k].2 * p[7] * 0.01 / 12.0) / sr; } let h = (0.45 * sr / f.max(8.0)) as usize; lv[o] = LV.iter().position(|q| *q <= h).unwrap_or(LV.len() - 1); if o == 0 { si = f * 0.5 / sr; } }
                    mx = (p[15] * 0.01 + lo * p[24] * 0.005).clamp(0.0, 1.0); let fc = (p[4] * exp2f(p[6] * 0.05 * v.fe * (0.4 + 0.6 * v.vel) + lo * p[23] * 0.03)).clamp(20.0, 19000.0); for q in v.f.iter_mut() { q.set(fc, 0.7 + p[5] * 0.1, sr); } }
                lf += p[22] / sr; if lf >= 1.0 { lf -= 1.0; } vl += 5.4 / sr; if vl >= 1.0 { vl -= 1.0; } v.gl *= gl; v.t += 1.0 / sr;
                match v.st { 1 => { v.amp += ca * (1.05 - v.amp); if v.amp >= 1.0 { v.amp = 1.0; v.st = 2; } } 2 => { v.amp = sus + cd * (v.amp - sus); } _ => { v.amp *= cr; } } if v.fup { v.fe += up; if v.fe >= 1.0 { v.fe = 1.0; v.fup = false; } } else { v.fe *= cf; }
                if v.amp < 2e-4 && v.st != 1 { v.st = 9; break; }
                let (mut a, mut b) = (0.0f32, 0.0f32); for o in 0..2 { let m = if o == 0 { 1.0 - mx } else { mx }; let t = if o == 0 { &ta[lv[0]] } else { &tb[lv[1]] }; for k in 0..u { let q = &mut v.ph[o][k]; if m > 0.001 { let x = *q * N as f32; let j = x as usize; let y = (t[j] + (t[j + 1] - t[j]) * (x - j as f32)) * m; a += y * pans[k].0; b += y * pans[k].1; } *q += inc[o][k]; if *q >= 1.0 { *q -= 1.0; } } }
                let mut c = 0.0; if sub > 0.001 { c += sin1(v.sb) * sub * (u as f32).sqrt(); } v.sb += si; if v.sb >= 1.0 { v.sb -= 1.0; } if noi > 0.001 { c += self.rng.next() * noi * (u as f32).sqrt(); }
                let e = v.amp * (0.15 + 0.85 * v.vel.powf(1.4)) * g; for (h, y) in [a + c, b + c].into_iter().enumerate() { let q = v.f[h].run(y * 0.7); let mut y = match ft { 1 => q.1, 2 => q.2, _ => q.0 }; if p[8] > 0.1 { y = (y * dg).tanh() * dm * 1.1; } if h == 0 { l[i] += y * e; } else { r[i] += y * e; } }
            } }
        self.v.retain(|v| v.st != 9); self.lfo = (l0 + p[22] / sr * l.len() as f32).fract(); self.vl = (v0 + 5.4 / sr * l.len() as f32).fract();
    }
}

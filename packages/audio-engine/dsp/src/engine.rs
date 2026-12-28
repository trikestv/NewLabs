//! Mixeur : transport, pistes, clips, notes, automation, envois, compensation de latence, master.
use crate::analysis::Lufs; use crate::dsp::*; use crate::fx::*; use crate::inst::*; use crate::pitch::Detector; use std::rc::Rc;

/// Courbe de fondu : quart de sinus élevé à une puissance. 1 : puissance constante, plus grand : départ lent, plus petit : départ rapide.
#[inline] fn fade(x: f32, e: f32) -> f32 { let y = (x.clamp(0.0, 1.0) * std::f32::consts::FRAC_PI_2).sin(); if (e - 1.0).abs() < 1e-3 { y } else { y.max(1e-6).powf(e) } }
#[derive(Clone)] pub struct Clip { pub smp: usize, pub start: f64, pub off: f64, pub dur: f64, pub gain: f32, pub fin: f32, pub fout: f32, pub ein: f32, pub eout: f32, pub rate: f64, pub rev: bool }
#[derive(Clone, Copy)] pub struct Note { pub s: f64, pub e: f64, pub n: u8, pub v: f32 }
/// slot -1 : piste (0 volume dB, 1 pan) ; sinon réglage `p` de l'effet `slot` (99 = dosage).
pub struct Auto { pub slot: i32, pub p: usize, pub pts: Vec<(f64, f32)> }
impl Auto { fn at(&self, b: f64) -> f32 { let p = &self.pts; let i = p.partition_point(|q| q.0 <= b); if i == 0 { return p[0].1; } if i >= p.len() { return p[p.len() - 1].1; } let (a, c) = (p[i - 1], p[i]); let t = ((b - a.0) / (c.0 - a.0).max(1e-9)) as f32; lerp(a.1, c.1, t) } }

pub struct Track { pub id: i32, pub bus: bool, pub inst: Inst, pub clips: Vec<Clip>, pub notes: Vec<Note>, act: Vec<(u8, f64)>, pub slots: Vec<Slot>, pub gain: f32, pub pan: f32, pub mute: bool, pub solo: bool, pub monitor: bool, /** Copie d'une piste pour s'entendre en direct : aucun retard ajouté, elle rejoint la sortie après le master. */ pub direct: bool, pub sends: Vec<(i32, f32)>, pub autos: Vec<Auto>, pub frozen: Option<Clip>, pub ab: bool,
    cg: [f32; 2], fresh: bool, pub l: Vec<f32>, pub r: Vec<f32>, pdc: [Delay; 2], pub pk: [f32; 2], dry: [Delay; 2], rms: [f32; 2], abm: f32, lat: usize, pub gr: f32, /** Blocs de suite sans rien en entrée ni en sortie. */ calme: u32 }
impl Track {
    fn new(id: i32, bus: bool) -> Self { let d = || [Delay::new(16384), Delay::new(16384)]; Self { id, bus, inst: Inst::None, clips: vec![], notes: vec![], act: Vec::with_capacity(64), slots: vec![], gain: 1.0, pan: 0.0, mute: false, solo: false, monitor: false, direct: false, sends: vec![], autos: vec![], frozen: None, ab: false, cg: [0.0; 2], fresh: true, l: vec![0.0; BLOCK], r: vec![0.0; BLOCK], pdc: d(), pk: [0.0; 2], dry: d(), rms: [0.0; 2], abm: 0.0, lat: 0, gr: 0.0, calme: 0 } }
    /// Rien d'audible dans le bloc.
    fn muette(&self) -> bool { self.l.iter().chain(&self.r).all(|x| x.abs() < 1e-5) }
    pub fn retard(&self) -> usize { self.chain_lat() }
    fn chain_lat(&self) -> usize { if self.frozen.is_some() { 0 } else { (self.inst.lat() + self.slots.iter().map(|s| s.lat()).sum::<usize>()).min(16000) } }
}
#[derive(Default)] pub struct Calib { pub on: bool, pub t: usize, pub rec: Vec<f32> }
pub struct Engine { pub sr: f32, pub bpm: f64, pub sig: u32, pub playing: bool, pub pos: f64, pub loop_on: bool, pub ls: f64, pub le: f64, pub metro: bool, pub metro_vol: f32, pub countin: f64, cinl: f64, pub tracks: Vec<Track>, pub smp: Vec<Option<Rc<Sample>>>, pub banks: Vec<Option<Rc<Bank>>>, click: (f32, f32, f32), pub lufs: Lufs, spec: Vec<f32>, si: usize, pub focus: (i32, i32), pub input: [Vec<f32>; 2], pub out: [Vec<f32>; 2], pub tuner: Option<Detector>, pub inpk: [f32; 2], pub calib: Calib, bl: Vec<f32>, br: Vec<f32>, /** Voix en direct, ajoutée après le master. */ vl: Vec<f32>, vr: Vec<f32>, md: [Delay; 2], fft: Fft, pub prev: Option<(Clip, f64)>, pub wrapped: u32, pub mute_out: bool, pub probe: [f32; 2], /** En écoute seulement : une piste muette depuis douze secondes ne calcule plus ses effets. L'export calcule toujours tout. */ pub repos: bool }
const Z: [f32; BLOCK] = [0.0; BLOCK];
impl Engine {
    pub fn new(sr: f32) -> Self { let b = || vec![0.0; BLOCK]; let mut e = Self { sr, bpm: 120.0, sig: 4, playing: false, pos: 0.0, loop_on: false, ls: 0.0, le: 0.0, metro: false, metro_vol: 0.5, countin: 0.0, cinl: 0.0, tracks: vec![], smp: vec![], banks: vec![], click: (0.0, 0.0, 0.0), lufs: Lufs::new(sr), spec: vec![0.0; 2048], si: 0, focus: (0, -1), input: [b(), b()], out: [b(), b()], tuner: None, inpk: [0.0; 2], calib: Calib::default(), bl: b(), br: b(), vl: b(), vr: b(), md: [Delay::new(16384), Delay::new(16384)], fft: Fft::new(2048), prev: None, wrapped: 0, mute_out: false, probe: [0.0; 2], repos: false }; e.tracks.push(Track::new(0, true)); e }
    pub fn spb(&self) -> f64 { self.sr as f64 * 60.0 / self.bpm }
    pub fn beat(&self) -> f64 { self.pos / self.spb() }
    /// Toute commande passe par ici : la piste se réveille.
    pub fn track(&mut self, id: i32) -> Option<&mut Track> { self.tracks.iter_mut().find(|t| t.id == id).map(|t| { t.calme = 0; t }) }
    /// Pistes dont les effets se reposent.
    pub fn endormies(&self) -> usize { let s = self.seuil(); self.tracks.iter().filter(|t| self.repos && t.calme >= s).count() }
    /// Douze secondes : plus long que l'écart entre deux répétitions du délai le plus lent.
    fn seuil(&self) -> u32 { (12.0 * self.sr) as u32 / BLOCK as u32 }
    /// Passe la piste dans ses effets, ou la laisse dormir. Faux : elle dort.
    fn chaine(&mut self, t: &mut Track, beat: f64, rolling: bool) -> bool {
        let vide = self.repos && !t.direct && t.muette(); if vide && t.calme >= self.seuil() { t.l.fill(0.0); t.r.fill(0.0); t.gr = 0.0; t.fresh = true; if self.focus.0 == t.id && self.focus.1 >= 0 { self.probe = [0.0; 2]; for _ in 0..BLOCK { self.spec[self.si] = 0.0; self.si = (self.si + 1) & 2047; } } return false; }
        self.run_chain(t, beat, rolling); t.calme = if vide && t.muette() && !t.slots.iter().any(|s| s.dehors()) { t.calme.saturating_add(1) } else { 0 }; true
    }
    pub fn add_track(&mut self, id: i32, bus: bool) { if self.track(id).is_none() { self.tracks.push(Track::new(id, bus)); } }
    pub fn seek(&mut self, beat: f64) { self.pos = (beat * self.spb()).round(); for t in self.tracks.iter_mut() { t.inst.all_off(); t.act.clear(); } }
    pub fn play(&mut self, countin: f64) { self.countin = countin * self.spb(); self.cinl = self.countin; self.playing = true; }
    pub fn stop(&mut self) { self.playing = false; self.countin = 0.0; for t in self.tracks.iter_mut() { t.inst.all_off(); t.act.clear(); } }
    pub fn set_bpm(&mut self, b: f64) { let bt = self.beat(); self.bpm = b.clamp(20.0, 400.0); self.pos = (bt * self.spb()).round(); }
    pub fn latency(&self) -> usize { let m = |bus: bool| self.tracks.iter().filter(|t| t.id != 0 && t.bus == bus && !t.direct).map(|t| t.chain_lat()).max().unwrap_or(0); m(false) + m(true) + self.tracks[0].chain_lat() }
    pub fn snap(&mut self) { for t in self.tracks.iter_mut() { t.fresh = true; for s in t.slots.iter_mut() { s.snap(); } } }
    fn clip(sm: &[Option<Rc<Sample>>], c: &Clip, sr: f64, start: f64, p0: f64, l: &mut [f32], r: &mut [f32]) {
        let s = match sm.get(c.smp).and_then(|s| s.as_ref()) { Some(s) => s, None => return }; let n = l.len() as f64; let len = (c.dur * sr).round(); if p0 + n <= start || p0 >= start + len { return; }
        let a = (start - p0).max(0.0) as usize; let b = ((start + len - p0).min(n)).max(0.0) as usize; let k = c.rate * s.sr as f64 / sr; let o = c.off * s.sr as f64; let o = if (k - 1.0).abs() < 1e-9 { o.round() } else { o }; let fi = (c.fin as f64 * sr).max(48.0); let fo = (c.fout as f64 * sr).max(48.0); let tot = len * k;
        for i in a..b { let t = p0 + i as f64 - start; let q = if c.rev { o + tot - 1.0 - t * k } else { o + t * k }; let mut g = c.gain; if t < fi { g *= fade((t / fi) as f32, c.ein); } let e = len - t; if e < fo { g *= fade((e / fo) as f32, c.eout); } l[i] += s.read(0, q) * g; r[i] += s.read(1, q) * g; }
    }
    pub fn process(&mut self) {
        let sr = self.sr; let spb = self.spb(); let n = BLOCK; for c in 0..2 { for x in &self.input[c] { self.inpk[c] = self.inpk[c].max(x.abs()); } }
        if let Some(t) = &mut self.tuner { for x in &self.input[0] { t.push(*x); } }
        // Segments de lecture du bloc : un seul, ou deux si la boucle se referme dedans.
        let mut segs: [(usize, usize, f64); 3] = [(0, 0, 0.0); 3]; let mut ns = 0; let mut wrap = usize::MAX; let rolling = self.playing && self.countin <= 0.0; let start = self.pos;
        if rolling { let mut o = 0; let mut p = self.pos; let (a, b) = ((self.ls * spb).round(), (self.le * spb).round()); while o < n && ns < 3 { let mut m = n - o; if self.loop_on && b > a + 512.0 && p < b && p + m as f64 >= b { m = (b - p) as usize; } if m > 0 { segs[ns] = (o, m, p); ns += 1; } o += m; p += m as f64; if self.loop_on && b > a + 512.0 && p == b { p = a; wrap = o; self.wrapped += 1; } } self.pos = p; }
        let beat0 = start / spb; let solo = self.tracks.iter().any(|t| t.solo && !t.bus); let nt = self.tracks.len(); let (mut mt, mut mb) = (0, 0);
        for t in self.tracks.iter_mut() { t.lat = t.chain_lat(); if t.id != 0 && !t.direct { if t.bus { mb = mb.max(t.lat) } else { mt = mt.max(t.lat) } } }
        for pass in 0..2 { for ti in 0..nt { if self.tracks[ti].id == 0 || self.tracks[ti].bus != (pass == 1) { continue; } let mut t = std::mem::replace(&mut self.tracks[ti], Track { slots: vec![], ..Track::empty() });
            if !t.bus { t.l.fill(0.0); t.r.fill(0.0);
                if let Some(f) = &t.frozen { for (o, m, p) in &segs[..ns] { Self::clip(&self.smp, f, sr as f64, (f.start * spb).round(), *p, &mut t.l[*o..o + m], &mut t.r[*o..o + m]); } }
                else { for (o, m, p) in &segs[..ns] { for c in &t.clips { Self::clip(&self.smp, c, sr as f64, (c.start * spb).round(), *p, &mut t.l[*o..o + m], &mut t.r[*o..o + m]); } }
                    if !matches!(t.inst, Inst::None) { let mut cur = 0usize;
                        for (o, m, p) in &segs[..ns] { if *o == wrap { for a in t.act.drain(..) { t.inst.off(a.0); } t.inst.all_off(); } let pe = p + *m as f64; let mut k = t.notes.partition_point(|x| (x.s * spb).round() < *p);
                            loop { let on = t.notes.get(k).map(|x| (x.s * spb).round()).filter(|x| *x < pe); let off = t.act.iter().enumerate().map(|(i, a)| (i, (a.1 * spb).round())).filter(|a| a.1 < pe).min_by(|a, b| a.1.total_cmp(&b.1));
                                let (at, is_on) = match (on, off) { (Some(a), Some(b)) => if b.1 <= a { (b.1, false) } else { (a, true) }, (Some(a), None) => (a, true), (None, Some(b)) => (b.1, false), _ => break };
                                let q = o + (at - p).max(0.0) as usize; if let Inst::Ext(x) = &mut t.inst { x.a(q); } else if q > cur { t.inst.run(&mut t.l[cur..q], &mut t.r[cur..q], sr); cur = q; }
                                if is_on { let x = t.notes[k]; t.inst.on(x.n, x.v, sr); t.act.push((x.n, x.e)); k += 1; } else if let Some(b) = off { let a = t.act.swap_remove(b.0); if !t.act.iter().any(|z| z.0 == a.0) { t.inst.off(a.0); } } } }
                        if let Inst::Ext(x) = &mut t.inst { x.run(&mut t.l, &mut t.r, &Ctx { sr, bpm: self.bpm as f32, beat: beat0, playing: rolling, sc: None }); } else if cur < n { t.inst.run(&mut t.l[cur..], &mut t.r[cur..], sr); } if wrap == n { t.act.clear(); t.inst.all_off(); } }
                    if t.monitor { for i in 0..n { t.l[i] += self.input[0][i]; t.r[i] += self.input[1][i]; } } } }
            let veille = self.chaine(&mut t, beat0, rolling); let audible = !t.mute && (!solo || t.solo || t.bus || t.direct); let mx = if t.direct { t.lat } else if t.bus { mb } else { mt }; if veille { self.mix(&mut t, audible, mx); } self.tracks[ti] = t; } }
        // Master
        let mut m = std::mem::replace(&mut self.tracks[0], Track { slots: vec![], ..Track::empty() }); let own = m.l.len(); debug_assert_eq!(own, BLOCK);
        for i in 0..n { self.md[0].push(self.bl[i]); self.md[1].push(self.br[i]); m.l[i] += self.md[0].at(mb); m.r[i] += self.md[1].at(mb); } self.bl.fill(0.0); self.br.fill(0.0);
        self.chaine(&mut m, beat0, rolling); let g = if m.mute { 0.0 } else { m.gain }; if m.fresh { m.fresh = false; m.cg[0] = g; } for i in 0..n { m.cg[0] += (g - m.cg[0]) * 0.01; let (a, b) = (m.l[i] * m.cg[0], m.r[i] * m.cg[0]); m.pk[0] = m.pk[0].max(a.abs()); m.pk[1] = m.pk[1].max(b.abs()); self.out[0][i] = a; self.out[1][i] = b; } m.l.fill(0.0); m.r.fill(0.0); self.tracks[0] = m;
        if rolling { let (a, b) = self.out.split_at(1); self.lufs.run(&a[0], &b[0]); } if self.focus.0 == 0 && self.focus.1 < 0 { for i in 0..n { self.spec[self.si] = 0.5 * (self.out[0][i] + self.out[1][i]); self.si = (self.si + 1) & 2047; } }
        if self.tracks.iter().any(|t| t.direct) { let g = self.tracks[0].cg[0]; let doux = |x: f32| { let a = x.abs(); if a <= 0.9 { x } else { x.signum() * (0.9 + 0.1 * ((a - 0.9) * 10.0).tanh()) } }; for i in 0..n { self.out[0][i] = doux(self.out[0][i] + self.vl[i] * g); self.out[1][i] = doux(self.out[1][i] + self.vr[i] * g); } self.vl.fill(0.0); self.vr.fill(0.0); }
        if self.mute_out { self.out[0].fill(0.0); self.out[1].fill(0.0); }
        // Écoute de la bibliothèque
        if let Some((c, p)) = &mut self.prev { let (a, b) = self.out.split_at_mut(1); Self::clip(&self.smp, c, sr as f64, 0.0, *p, &mut a[0], &mut b[0]); *p += n as f64; if *p > c.dur * sr as f64 { self.prev = None; } }
        // Métronome et décompte
        if self.playing && (self.metro || self.countin > 0.0) { for i in 0..n { let q = if self.countin > 0.0 { self.cinl - self.countin + i as f64 } else { let mut v = f64::NAN; for (o, m, p) in &segs[..ns] { if i >= *o && i < o + m { v = p + (i - o) as f64; } } v }; if q.is_nan() { continue; } let b = q / spb; let k = b.round(); if (q - (k * spb).round()).abs() < 0.5 { self.click = (1.0, if (k as i64).rem_euclid(self.sig as i64) == 0 { 1760.0 } else { 1180.0 }, 0.0); }
            if self.click.0 > 1e-3 { self.click.2 = (self.click.2 + self.click.1 / sr).fract(); let y = sin1(self.click.2) * self.click.0 * self.metro_vol * 0.5; self.click.0 *= 0.9975; self.out[0][i] += y; self.out[1][i] += y; } } }
        if self.playing && self.countin > 0.0 { self.countin -= n as f64; }
        // Calibrage : 5 clics, capture de l'entrée
        if self.calib.on { let gap = (sr * 0.5) as usize; for i in 0..n { let k = (self.calib.t + i) % gap; let on = (self.calib.t + i) / gap < 5 && k < 96; let y = if on { 0.8 * (std::f32::consts::PI * k as f32 / 8.0).sin() * (1.0 - k as f32 / 96.0) } else { 0.0 }; self.out[0][i] = y; self.out[1][i] = y; self.calib.rec.push(self.input[0][i]); } self.calib.t += n; if self.calib.t > gap * 6 { self.calib.on = false; } }
        for c in 0..2 { for x in self.out[c].iter_mut() { if !x.is_finite() { *x = 0.0; } } }
    }
    fn run_chain(&mut self, t: &mut Track, beat: f64, rolling: bool) {
        if rolling { for i in 0..t.autos.len() { let (s, p, v) = { let a = &t.autos[i]; if a.pts.is_empty() { continue; } (a.slot, a.p, a.at(beat)) }; if s < 0 { if p == 0 { t.gain = if v <= -59.5 { 0.0 } else { db(v) }; } else { t.pan = v; } } else if let Some(sl) = t.slots.get_mut(s as usize) { if p == 99 { sl.mix = v * 0.01; } else { sl.set(p, v); } } } }
        let lat = t.lat; for i in 0..BLOCK { t.dry[0].push(t.l[i]); t.dry[1].push(t.r[i]); } t.gr = 0.0;
        if t.frozen.is_none() { for k in 0..t.slots.len() { let sc = t.slots[k].sc; let src = if sc >= 0 { self.tracks.iter().find(|q| q.id == sc && q.id != t.id) } else { None }; let cx = Ctx { sr: self.sr, bpm: self.bpm as f32, beat, playing: rolling, sc: if sc >= 0 { Some(src.map_or((&Z[..], &Z[..]), |q| (&q.l[..], &q.r[..]))) } else { None } }; t.slots[k].run(&mut t.l, &mut t.r, &cx);
            if self.focus == (t.id, k as i32) { self.probe = t.slots[k].probe(); for i in 0..BLOCK { self.spec[self.si] = 0.5 * (t.l[i] + t.r[i]); self.si = (self.si + 1) & 2047; } } } }
        // Comparaison A/B à volume égal
        let mut e = [0f32; 2]; for i in 0..BLOCK { let (a, b) = (t.dry[0].at(lat + BLOCK - 1 - i), t.dry[1].at(lat + BLOCK - 1 - i)); e[0] += a * a + b * b; e[1] += t.l[i] * t.l[i] + t.r[i] * t.r[i]; } for q in 0..2 { if e[q] > 1e-7 { t.rms[q] += (e[q] - t.rms[q]) * if t.rms[q] == 0.0 { 1.0 } else { 0.012 }; } }
        let tg = if t.ab { 1.0 } else { 0.0 }; if t.ab || t.abm > 1e-4 { let g = (t.rms[1] / t.rms[0].max(1e-9)).sqrt().clamp(0.05, 20.0); for i in 0..BLOCK { t.abm += (tg - t.abm) * 0.004; let (a, b) = (t.dry[0].at(lat + BLOCK - 1 - i) * g, t.dry[1].at(lat + BLOCK - 1 - i) * g); t.l[i] += (a - t.l[i]) * t.abm; t.r[i] += (b - t.r[i]) * t.abm; } }
    }
    fn mix(&mut self, t: &mut Track, audible: bool, max: usize) {
        let g = if audible { t.gain } else { 0.0 }; let a = (t.pan * 0.01).clamp(-1.0, 1.0); let (tl, tr) = (g * (1.0 - a.max(0.0)).sqrt(), g * (1.0 + a.min(0.0)).sqrt()); let d = max - t.lat; let (sl, sr) = ((tl - t.cg[0]) / BLOCK as f32, (tr - t.cg[1]) / BLOCK as f32); let first = t.fresh; t.fresh = false; if first { t.cg = [tl, tr]; }
        for i in 0..BLOCK { t.pdc[0].push(t.l[i]); t.pdc[1].push(t.r[i]); t.l[i] = t.pdc[0].at(d) * t.cg[0]; t.r[i] = t.pdc[1].at(d) * t.cg[1]; if !first { t.cg[0] += sl; t.cg[1] += sr; } t.pk[0] = t.pk[0].max(t.l[i].abs()); t.pk[1] = t.pk[1].max(t.r[i].abs()); } t.cg = [tl, tr];
        if t.bus { let m = &mut self.tracks[0]; for i in 0..BLOCK { m.l[i] += t.l[i]; m.r[i] += t.r[i]; } t.l.fill(0.0); t.r.fill(0.0); }
        else { let (a, b) = if t.direct { (&mut self.vl, &mut self.vr) } else { (&mut self.bl, &mut self.br) }; for i in 0..BLOCK { a[i] += t.l[i]; b[i] += t.r[i]; } for (b, g) in &t.sends { if let Some(q) = self.tracks.iter_mut().find(|q| q.bus && q.id == *b && q.id != 0) { for i in 0..BLOCK { q.l[i] += t.l[i] * g; q.r[i] += t.r[i] * g; } } } }
    }
    pub fn spectrum(&mut self) -> Vec<f32> { let mut re: Vec<f32> = (0..2048).map(|i| self.spec[(self.si + i) & 2047] * (0.5 - 0.5 * (std::f32::consts::TAU * i as f32 / 2048.0).cos())).collect(); let mut im = vec![0.0; 2048]; self.fft.run(&mut re, &mut im, false); (0..1024).map(|k| to_db((re[k] * re[k] + im[k] * im[k]).sqrt() / 512.0).max(-120.0)).collect() }
}
impl Track { fn empty() -> Self { Self { id: -1, bus: false, inst: Inst::None, clips: vec![], notes: vec![], act: vec![], slots: vec![], gain: 0.0, pan: 0.0, mute: true, solo: false, monitor: false, direct: false, sends: vec![], autos: vec![], frozen: None, ab: false, cg: [0.0; 2], fresh: true, l: vec![], r: vec![], pdc: [Delay { buf: vec![], w: 0, mask: 0 }, Delay { buf: vec![], w: 0, mask: 0 }], pk: [0.0; 2], dry: [Delay { buf: vec![], w: 0, mask: 0 }, Delay { buf: vec![], w: 0, mask: 0 }], rms: [0.0; 2], abm: 0.0, lat: 0, gr: 0.0, calme: 0 } } }

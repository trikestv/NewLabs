//! Passe un fichier WAV (16 bits ou flottant, 48 kHz) dans une chaîne d'effets :
//! `cargo run --release --example essai -- entree.wav sortie.wav "reply:who=2,n=3;rev_room"`
use newlabs_dsp::{dsp::BLOCK, fx::*};
fn main() {
    let a: Vec<String> = std::env::args().collect(); let d = std::fs::read(&a[1]).expect("fichier"); let (mut i, mut ch, mut bits, mut raw) = (12, 1usize, 16u16, &d[0..0]);
    while i + 8 <= d.len() { let n = u32::from_le_bytes(d[i + 4..i + 8].try_into().unwrap()) as usize; let e = (i + 8 + n).min(d.len()); match &d[i..i + 4] { b"fmt " => { ch = d[i + 10] as usize; bits = d[i + 22] as u16; } b"data" => raw = &d[i + 8..e], _ => {} } i = i + 8 + n + (n & 1); }
    let x: Vec<f32> = if bits == 32 { raw.chunks_exact(4).map(|b| f32::from_le_bytes(b.try_into().unwrap())).collect() } else { raw.chunks_exact(2).map(|b| i16::from_le_bytes(b.try_into().unwrap()) as f32 / 32768.0).collect() };
    let n = x.len() / ch / BLOCK * BLOCK; let mut l: Vec<f32> = (0..n).map(|k| x[k * ch]).collect(); let mut r: Vec<f32> = (0..n).map(|k| x[k * ch + ch - 1]).collect(); let rms = |v: &[f32]| 10.0 * (v.iter().map(|x| x * x).sum::<f32>() / v.len() as f32 + 1e-12).log10(); let e0 = rms(&l);
    for f in a[3].split(';').filter(|f| !f.is_empty()) { let (id, ps) = f.split_once(':').unwrap_or((f, "")); let ty = find(id).expect("effet inconnu"); let mut s = Slot::new(ty, 48000.0);
        for q in ps.split(',').filter(|q| !q.is_empty()) { let (k, v) = q.split_once('=').unwrap(); let v: f32 = v.parse().unwrap(); if k == "mix" { s.mix = v * 0.01; } else { s.set(catalog()[ty].ps.iter().position(|p| p.k == k).expect(k), v); } } s.snap();
        let t = std::time::Instant::now(); for b in 0..n / BLOCK { let q = b * BLOCK..(b + 1) * BLOCK; let c = Ctx { sr: 48000.0, bpm: 120.0, beat: (b * BLOCK) as f64 / 24000.0, playing: true, sc: None }; s.run(&mut l[q.clone()], &mut r[q], &c); }
        let pk = l.iter().chain(&r).fold(0f32, |a, b| a.max(b.abs())); println!("{:<10} {:5.2} % d'un coeur  niveau {:+5.1} dB  crête {:.2}", id, t.elapsed().as_secs_f32() / (n as f32 / 48000.0) * 100.0, rms(&l) - e0, pk); }
    let mut o = b"RIFF\0\0\0\0WAVEfmt \x10\0\0\0\x03\0\x02\0\x80\xbb\0\0\0\xdc\x05\0\x08\0\x20\0data".to_vec(); let m = (n * 8) as u32; o.extend(m.to_le_bytes()); for k in 0..n { o.extend(l[k].to_le_bytes()); o.extend(r[k].to_le_bytes()); } let t = (o.len() - 8) as u32; o[4..8].copy_from_slice(&t.to_le_bytes()); std::fs::write(&a[2], o).unwrap();
}

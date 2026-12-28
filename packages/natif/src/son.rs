//! Carte son sous Windows (WASAPI). « Partagé » : la plus petite période que Windows accepte, les autres programmes s'entendent toujours. « Exclusif » : la carte n'obéit qu'à NewLabs, avec le moins de retard possible. Le micro, lui, est toujours partagé : Discord continue d'entendre la personne.
use crate::{coeur::Retour, flux::Anneau, moteur::{Choix, Infos, Prise, Table}}; use std::{sync::{atomic::{AtomicBool, Ordering::Relaxed}, mpsc::{sync_channel, Sender}, Arc}, time::{Duration, Instant}};
use wasapi::*; use windows::Win32::{Foundation::HANDLE, Media::Audio::IAudioSessionManager, System::{Com::CLSCTX_ALL, Threading::{AvRevertMmThreadCharacteristics, AvSetMmThreadCharacteristicsW}}};

/// Un périphérique : identifiant, nom affiché, vrai si c'est celui de Windows par défaut.
pub type Appareil = (String, String, bool);
pub fn appareils() -> Result<(Vec<Appareil>, Vec<Appareil>), String> {
    // Un fil à part : la page peut appeler ceci depuis un fil où COM est déjà réglé autrement.
    std::thread::spawn(|| { let _ = initialize_mta(); let e = DeviceEnumerator::new().map_err(dit)?; let liste = |d: Direction| -> Result<Vec<Appareil>, String> { let def = e.get_default_device(&d).and_then(|x| x.get_id()).unwrap_or_default(); let c = e.get_device_collection(&d).map_err(dit)?; Ok(c.into_iter().filter_map(|x| x.ok()).filter_map(|x| { let id = x.get_id().ok()?; let nom = x.get_friendlyname().ok()?; let def = id == def; Some((id, nom, def)) }).collect()) }; Ok((liste(Direction::Render)?, liste(Direction::Capture)?)) }).join().map_err(|_| "La liste des cartes son n’a pas répondu.".to_string())?
}
fn dit(e: WasapiError) -> String { let c = if let WasapiError::Windows(w) = &e { w.code().0 as u32 } else { 0 }; match c { 0x8889_000A => "Cette carte son est déjà prise par un autre programme.".into(), 0x8889_000E => "Windows interdit le mode exclusif pour cette carte son. Autorise-le dans ses propriétés avancées, ou choisis le mode partagé.".into(), 0x8889_0004 => "La carte son a été débranchée ou changée.".into(), 0x8889_0008 => "Cette carte son refuse ce format.".into(), 0x8889_0010 => "Le service audio de Windows ne tourne pas.".into(), 0x8007_0005 => "Windows refuse l’accès au micro. Autorise-le dans Paramètres, Confidentialité, Microphone.".into(), _ => format!("La carte son a répondu une erreur ({e}).") } }
/// Priorité « Pro Audio » de Windows pour le fil en cours, rendue à la fin.
struct Priorite(HANDLE); impl Priorite { fn new() -> Option<Self> { let mut n = 0; unsafe { AvSetMmThreadCharacteristicsW(windows::core::w!("Pro Audio"), &mut n) }.ok().map(Self) } } impl Drop for Priorite { fn drop(&mut self) { let _ = unsafe { AvRevertMmThreadCharacteristics(self.0) }; } }

/// Un flux ouvert. `trames` : ce que la carte demande ou livre à chaque réveil.
struct Ouvert { client: AudioClient, h: Handle, f: WaveFormat, trames: u32, tampon: u32, exclusif: bool, nom: String }
fn ouvre(id: &str, d: Direction, exclusif: bool, trames: u32, sr: u32) -> Result<Ouvert, String> {
    let e = DeviceEnumerator::new().map_err(dit)?; let dev = if id.is_empty() { e.get_default_device(&d) } else { e.get_device(id) }.map_err(|_| if d == Direction::Render { "Cette sortie audio n’est plus là." } else { "Ce micro n’est plus là." }.to_string())?; let nom = dev.get_friendlyname().unwrap_or_default(); let mix = dev.get_iaudioclient().map_err(dit)?.get_mixformat().map_err(dit)?;
    if exclusif {
        let mut freq = vec![sr, mix.get_samplespersec(), 48000, 44100, 96000]; freq.retain(|x| *x > 0); let mut derniere = "Cette carte son n’accepte pas le mode exclusif.".to_string();
        for hz in freq { for (b, v, t) in [(32, 32, SampleType::Float), (32, 32, SampleType::Int), (32, 24, SampleType::Int), (24, 24, SampleType::Int), (16, 16, SampleType::Int)] { for ch in [2usize, mix.get_nchannels() as usize, 1] {
            let mut c = dev.get_iaudioclient().map_err(dit)?; let Ok(f) = c.is_supported_exclusive_with_quirks(&WaveFormat::new(b, v, &t, hz as usize, ch, None)) else { continue };
            let per = c.calculate_aligned_period_near((trames as f64 * 1e7 / hz as f64) as i64, Some(128), &f).map_err(dit)?; let mut r = c.initialize_client(&f, &d, &StreamMode::EventsExclusive { period_hns: per });
            if matches!(&r, Err(WasapiError::Windows(w)) if w.code().0 as u32 == 0x8889_0019) { let n = c.get_buffer_size().map_err(dit)?; c = dev.get_iaudioclient().map_err(dit)?; r = c.initialize_client(&f, &d, &StreamMode::EventsExclusive { period_hns: calculate_period_100ns(n as i64, hz as i64) }); }
            match r { Ok(()) => { let h = c.set_get_eventhandle().map_err(dit)?; let n = c.get_buffer_size().map_err(dit)?; return Ok(Ouvert { client: c, h, f, trames: n, tampon: n, exclusif: true, nom }); } Err(x) => derniere = dit(x) }
        } } } return Err(derniere);
    }
    // Période courte de Windows 10 et 11, sans changer de format. Sinon l'ancienne méthode, toujours possible.
    let mut c = dev.get_iaudioclient().map_err(dit)?; if let Ok(p) = c.get_shared_mode_engine_period(&mix) { let pas = p.fundamental.max(1); let n = (trames.max(p.min).div_ceil(pas) * pas).clamp(p.min, p.max.max(p.min)); if c.initialize_shared_audio_stream(&mix, TimingMode::Events, n).is_ok() { let h = c.set_get_eventhandle().map_err(dit)?; let t = c.get_buffer_size().map_err(dit)?; return Ok(Ouvert { client: c, h, f: mix, trames: n, tampon: t, exclusif: false, nom }); } }
    let mut c = dev.get_iaudioclient().map_err(dit)?; let (def, _) = c.get_device_period().map_err(dit)?; c.initialize_client(&mix, &d, &StreamMode::EventsShared { autoconvert: true, buffer_duration_hns: def * 2 }).map_err(dit)?; let h = c.set_get_eventhandle().map_err(dit)?; let t = c.get_buffer_size().map_err(dit)?; let n = (def as f64 * mix.get_samplespersec() as f64 / 1e7).round() as u32; Ok(Ouvert { client: c, h, f: mix, trames: n, tampon: t, exclusif: false, nom })
}
/// Format des échantillons de la carte.
#[derive(Clone, Copy)] enum Ech { F32, I32, I24, I16 }
impl Ech { fn de(f: &WaveFormat) -> Result<Self, String> { Ok(match (f.get_subformat().map_err(dit)?, f.get_bitspersample()) { (SampleType::Float, 32) => Ech::F32, (SampleType::Int, 32) => Ech::I32, (SampleType::Int, 24) => Ech::I24, (SampleType::Int, 16) => Ech::I16, _ => return Err("Cette carte son parle un format que NewLabs ne connaît pas.".into()) }) }
    fn oct(self) -> usize { match self { Ech::I24 => 3, Ech::I16 => 2, _ => 4 } } fn nom(self) -> &'static str { match self { Ech::F32 => "32 bits flottants", Ech::I32 => "32 bits", Ech::I24 => "24 bits", Ech::I16 => "16 bits" } }
    #[inline] fn pose(self, o: &mut [u8], x: f32, alea: &mut u32) { let x = x.clamp(-1.0, 1.0); match self { Ech::F32 => o.copy_from_slice(&x.to_le_bytes()), Ech::I32 => o.copy_from_slice(&((x as f64 * 2147483520.0) as i32).to_le_bytes()), Ech::I24 => o.copy_from_slice(&((x as f64 * 8388607.0).round() as i32).to_le_bytes()[..3]),
        // 16 bits : un bruit minuscule évite la distorsion des sons très faibles.
        Ech::I16 => { let mut r = || { *alea = alea.wrapping_mul(1664525).wrapping_add(1013904223); (*alea >> 16) as f32 / 65536.0 }; let d = r() - r(); o.copy_from_slice(&((x * 32766.0 + d).round() as i16).to_le_bytes()) } } }
    #[inline] fn lis(self, o: &[u8]) -> f32 { match self { Ech::F32 => f32::from_le_bytes([o[0], o[1], o[2], o[3]]), Ech::I32 => i32::from_le_bytes([o[0], o[1], o[2], o[3]]) as f32 / 2147483648.0, Ech::I24 => (i32::from_le_bytes([0, o[0], o[1], o[2]]) >> 8) as f32 / 8388608.0, Ech::I16 => i16::from_le_bytes([o[0], o[1]]) as f32 / 32768.0 } }
}
fn retard(c: &AudioClient) -> f64 { unsafe { c.as_iaudioclient().GetStreamLatency() }.map(|x| x as f64 / 1e4).unwrap_or(0.0) }

/// Fréquence, taille d'un paquet, retard en millisecondes, nom.
pub type Micro = (f64, usize, f64, String);
/// Le micro a son propre fil et son propre rythme.
pub fn micro(id: String, trames: u32, a: Arc<Anneau>, stop: Arc<AtomicBool>, dehors: Sender<Retour>) -> Result<(Micro, std::thread::JoinHandle<()>), String> {
    let (tx, rx) = sync_channel::<Result<Micro, String>>(1); let fil = std::thread::Builder::new().name("newlabs-micro".into()).spawn(move || { let _ = initialize_mta();
        let go = || -> Result<(), String> { let o = ouvre(&id, Direction::Capture, false, trames, 0)?; let ech = Ech::de(&o.f)?; let (ch, pas) = (o.f.get_nchannels() as usize, o.f.get_blockalign() as usize); let cc = o.client.get_audiocaptureclient().map_err(dit)?; let mut b = vec![0u8; pas * (o.tampon as usize).max(8192) * 2]; let sr = o.f.get_samplespersec() as f64; let _p = Priorite::new(); o.client.start_stream().map_err(dit)?; let _ = tx.send(Ok((sr, o.trames as usize, retard(&o.client).max(o.trames as f64 * 1000.0 / sr), o.nom.clone()))); let w = ech.oct(); let mut muet = 0;
            while !stop.load(Relaxed) { if o.h.wait_for_event(200).is_err() { muet += 1; if muet > 15 { return Err("Le micro ne répond plus.".into()); } } else { muet = 0; }
                loop { if cc.get_next_packet_size().map_err(dit)?.unwrap_or(0) == 0 { break; } let (n, i) = cc.read_from_device(&mut b).map_err(dit)?; if n == 0 { break; } let vide = i.flags.silent; a.pousse(b[..n as usize * pas].chunks_exact(pas).map(|t| if vide { [0.0; 2] } else { let g = ech.lis(&t[..w]); [g, if ch > 1 { ech.lis(&t[w..2 * w]) } else { g }] })); } }
            let _ = o.client.stop_stream(); Ok(()) };
        if let Err(e) = go() { if tx.try_send(Err(e.clone())).is_err() { let _ = dehors.send(Retour::MicroPerdu(e)); } } }).map_err(|e| e.to_string())?;
    match rx.recv_timeout(Duration::from_secs(8)) { Ok(Ok(m)) => Ok((m, fil)), Ok(Err(e)) => Err(e), Err(_) => Err("Le micro ne répond pas.".into()) }
}
/// Sortie et micro que Windows utilise par défaut en ce moment. Vide : aucun.
pub fn defauts() -> (String, String) { std::thread::spawn(|| { let _ = initialize_mta(); DeviceEnumerator::new().map(|e| (defaut(&e, Direction::Render), defaut(&e, Direction::Capture))).unwrap_or_default() }).join().unwrap_or_default() }
fn defaut(e: &DeviceEnumerator, d: Direction) -> String { e.get_default_device(&d).and_then(|x| x.get_id()).unwrap_or_default() }
/// Vrai si Windows a choisi un autre appareil. Un trou passager (plus aucun appareil) n'en est pas un : l'ancien reste la référence.
fn change(avant: &mut String, la: String) -> bool { if la.is_empty() || la == *avant { return false; } let oui = !avant.is_empty(); *avant = la; oui }
/// À côté du fil audio, une fois par seconde : le casque qu'on vient de brancher est-il devenu la sortie de Windows, et NewLabs est-il coupé dans le mélangeur ?
pub fn guette(sortie: String, mut avant: (String, String), suit: Arc<AtomicBool>, remet: Arc<AtomicBool>, stop: Arc<AtomicBool>, dehors: Sender<Retour>) -> Option<std::thread::JoinHandle<()>> {
    std::thread::Builder::new().name("newlabs-guet".into()).spawn(move || { let _ = initialize_mta(); let Ok(e) = DeviceEnumerator::new() else { return }; let id = if sortie.is_empty() { avant.0.clone() } else { sortie.clone() };
        // Le volume de NewLabs dans le mélangeur de Windows : celui de ce programme, sur cette sortie.
        let vol = e.get_device(&id).ok().and_then(|d| unsafe { d.as_immdevice().Activate::<IAudioSessionManager>(CLSCTX_ALL, None) }.ok()).and_then(|m| unsafe { m.GetSimpleAudioVolume(None, 0) }.ok()); let mut muet = false; let mut k = 0u32;
        while !stop.load(Relaxed) { if remet.swap(false, Relaxed) { if let Some(v) = &vol { unsafe { let _ = v.SetMute(false, std::ptr::null()); if v.GetMasterVolume().unwrap_or(1.0) < 0.05 { let _ = v.SetMasterVolume(1.0, std::ptr::null()); } } } }
            if k % 10 == 0 { if change(&mut avant.0, defaut(&e, Direction::Render)) && sortie.is_empty() { let _ = dehors.send(Retour::Change(false)); } if change(&mut avant.1, defaut(&e, Direction::Capture)) && suit.load(Relaxed) { let _ = dehors.send(Retour::Change(true)); }
                if let Some(v) = &vol { let m = unsafe { v.GetMute().map(|b| b.as_bool()).unwrap_or(false) || v.GetMasterVolume().unwrap_or(1.0) < 0.005 }; if m && !muet { let _ = dehors.send(Retour::Muet); } muet = m; } }
            k = k.wrapping_add(1); std::thread::sleep(Duration::from_millis(100)); } }).ok()
}
#[cfg(test)] mod tests { use super::change; #[test] fn suit_la_sortie_de_windows() { let mut a = "enceintes".to_string(); assert!(!change(&mut a, "enceintes".into())); assert!(!change(&mut a, String::new())); assert!(change(&mut a, "casque".into())); assert!(!change(&mut a, "casque".into())); assert!(change(&mut a, "enceintes".into())); let mut b = String::new(); assert!(!change(&mut b, "enceintes".into())); assert_eq!(b, "enceintes"); } }
pub fn joue(c: Choix, p: Prise) {
    let _ = initialize_mta(); let mut pret = false;
    let mut go = || -> Result<(), String> {
        let trames = c.trames.clamp(16, 4096); let o = ouvre(&c.sortie, Direction::Render, c.exclusif, trames, c.sr)?; let ech = Ech::de(&o.f)?; let (sr, ch, pas) = (o.f.get_samplespersec(), o.f.get_nchannels() as usize, o.f.get_blockalign() as usize); let rc = o.client.get_audiorenderclient().map_err(dit)?; let mut t = Table::new(sr as f32); let mut i = Infos { sr: sr as f64, trames: o.trames, exclusif: o.exclusif, nom: o.nom.clone(), format: ech.nom().into(), ..Default::default() };
        // Partagé : deux périodes d'avance au plus. Exclusif : la carte en joue une pendant qu'on remplit l'autre.
        let vise = if o.exclusif { o.tampon } else { (o.trames * 2).min(o.tampon) }; let mut b = vec![0u8; pas * o.tampon as usize]; let w = ech.oct(); let mut alea = 1u32; rc.write_to_device(vise as usize, &b[..vise as usize * pas], None).map_err(dit)?; i.sortie_ms = retard(&o.client) + (vise as f64 + 128.0) * 1000.0 / sr as f64; let _p = Priorite::new(); o.client.start_stream().map_err(dit)?; pret = true; let _ = p.pret.send(Ok(i)); let mut muet = 0; /* réveils où la carte n'avait plus rien à jouer, depuis `t0` */ let (mut vides, mut t0, mut dit_) = (0u32, Instant::now(), false);
        while !p.stop.load(Relaxed) {
            if o.h.wait_for_event(200).is_err() { muet += 1; if muet > 15 { return Err("La carte son ne répond plus.".into()); } } else { muet = 0; }
            t.ordres(&p);
            // Au repos, la carte est arrêtée et l'ordinateur peut se mettre en veille. Le premier ordre venu la relance.
            if t.dort { o.client.stop_stream().map_err(dit)?; while t.dort && !p.stop.load(Relaxed) { std::thread::sleep(Duration::from_millis(8)); t.ordres(&p); } if p.stop.load(Relaxed) { break; } let _ = o.client.reset_stream(); rc.write_to_device(vise as usize, &vec![0u8; vise as usize * pas], None).map_err(dit)?; o.client.start_stream().map_err(dit)?; (vides, t0, muet) = (0, Instant::now(), 0); continue; }
            let n = if o.exclusif { o.tampon } else { let reste = o.client.get_current_padding().map_err(dit)?; if reste == 0 && t0.elapsed().as_millis() > 500 { vides += 1; if vides > 8 && !dit_ { dit_ = true; let _ = p.tx.send(Retour::Craque); } } if t0.elapsed().as_secs() >= 4 { (vides, t0) = (0, Instant::now() - Duration::from_millis(600)); } vise.saturating_sub(reste) } as usize; if n == 0 { continue; } let s = &mut b[..n * pas]; s.fill(0);
            t.sort(n, &p, |k, l, r| { let q = &mut s[k * pas..(k + 1) * pas]; if ch > 1 { ech.pose(&mut q[..w], l, &mut alea); ech.pose(&mut q[w..2 * w], r, &mut alea); } else { ech.pose(&mut q[..w], (l + r) * 0.5, &mut alea); } }); rc.write_to_device(n, s, None).map_err(dit)?;
        } let _ = o.client.stop_stream(); Ok(()) };
    if let Err(e) = go() { if pret { let _ = p.tx.send(Retour::Perdu(e)); } else { let _ = p.pret.send(Err(e)); } }
}

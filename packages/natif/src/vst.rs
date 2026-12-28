//! Plugins VST3. Une instance a deux moitiés : la commande (création, état, fenêtre), sur le fil principal, et le son (`Greffon`), sur le fil audio. Elles ne se parlent que par des files. Un module chargé n'est jamais déchargé : beaucoup de plugins ne le supportent pas.
#![allow(non_upper_case_globals)]
use newlabs_dsp::{dsp::BLOCK, fx::{Ctx, Fx}, inst::ExtInst}; use std::{cell::{Cell, UnsafeCell}, collections::HashMap, ffi::{c_char, c_void, CStr}, path::{Path, PathBuf}, ptr::null_mut, sync::{atomic::{AtomicBool, AtomicU32, Ordering::Relaxed}, mpsc::{channel, Receiver, Sender}, Arc, Mutex, OnceLock}};
use vst3::{Class, ComPtr, ComWrapper, Interface, Steinberg::{*, Vst::{*, Event_::EventTypes_, ProcessContext_::StatesAndFlags_}}};

/// Ce qu'on sait d'un plugin sans le lancer. `cid` : son identifiant, en hexadécimal.
#[derive(Clone, Debug, Default, PartialEq, serde::Serialize, serde::Deserialize)] pub struct Fiche { pub cid: String, pub chemin: String, pub nom: String, pub editeur: String, pub version: String, pub genre: String, pub instrument: bool }
/// Un réglage du plugin, avec sa valeur entre 0 et 1 et le texte que le plugin en donne.
#[derive(Clone, Debug, Default, serde::Serialize)] pub struct Reglage { pub id: u32, pub nom: String, pub unite: String, pub v: f64, pub def: f64, pub pas: i32, pub texte: String }

fn s8(v: &[c_char]) -> String { let n = v.iter().position(|c| *c == 0).unwrap_or(v.len()); String::from_utf8_lossy(&v[..n].iter().map(|c| *c as u8).collect::<Vec<_>>()).trim().to_string() }
fn s16(v: &[TChar]) -> String { let n = v.iter().position(|c| *c == 0).unwrap_or(v.len()); String::from_utf16_lossy(&v[..n].iter().map(|c| *c as u16).collect::<Vec<_>>()).trim().to_string() }
fn pose16(s: &str, o: &mut [TChar]) { let n = o.len() - 1; let mut i = 0; for c in s.encode_utf16().take(n) { o[i] = c as TChar; i += 1; } o[i] = 0; }
fn hexa(t: &TUID) -> String { t.iter().map(|b| format!("{:02X}", *b as u8)).collect() }
fn tuid(s: &str) -> Option<TUID> { if s.len() != 32 || !s.is_ascii() { return None; } let mut t: TUID = [0; 16]; for (i, b) in t.iter_mut().enumerate() { *b = u8::from_str_radix(&s[i * 2..i * 2 + 2], 16).ok()? as _; } Some(t) }

// ── Modules ──
struct Module { _lib: libloading::Library, usine: ComPtr<IPluginFactory> } unsafe impl Send for Module {} unsafe impl Sync for Module {}
/// Le programme à charger : le fichier lui-même, ou celui rangé dans le dossier `Nom.vst3/Contents/<machine>/`.
fn binaire(p: &Path) -> Option<PathBuf> {
    if p.is_file() { return Some(p.into()); } let (d, x) = if cfg!(windows) { ("x86_64-win", "vst3") } else { ("x86_64-linux", "so") }; let d = p.join("Contents").join(d); let nom = p.file_stem()?.to_string_lossy().into_owned(); let f = d.join(format!("{nom}.{x}")); if f.is_file() { return Some(f); }
    std::fs::read_dir(d).ok()?.flatten().map(|e| e.path()).find(|f| f.is_file() && f.extension().is_some_and(|e| e.eq_ignore_ascii_case(x)))
}
fn module(chemin: &str) -> Result<Arc<Module>, String> {
    static M: OnceLock<Mutex<HashMap<String, Arc<Module>>>> = OnceLock::new(); let mut m = M.get_or_init(Default::default).lock().map_err(|e| e.to_string())?; if let Some(x) = m.get(chemin) { return Ok(x.clone()); }
    let f = binaire(Path::new(chemin)).ok_or("Ce plugin n’est plus à sa place.")?; let non = |_| "Ce plugin ne s’ouvre pas sur cet ordinateur.".to_string();
    let x = unsafe { let lib = libloading::Library::new(&f).map_err(non)?;
        #[cfg(windows)] if let Ok(i) = lib.get::<unsafe extern "system" fn() -> bool>(b"InitDll\0") { if !i() { return Err("Ce plugin a refusé de démarrer.".into()); } }
        #[cfg(not(windows))] if let Ok(i) = lib.get::<unsafe extern "system" fn(*mut c_void) -> bool>(b"ModuleEntry\0") { if !i(null_mut()) { return Err("Ce plugin a refusé de démarrer.".into()); } }
        let g = lib.get::<unsafe extern "system" fn() -> *mut IPluginFactory>(b"GetPluginFactory\0").map_err(non)?; let usine = ComPtr::from_raw(g()).ok_or("Ce fichier n’est pas un plugin VST3.")?; Module { _lib: lib, usine } };
    let x = Arc::new(x); m.insert(chemin.into(), x.clone()); Ok(x)
}
/// Lit les plugins d'un module. À lancer dans un programme à part : un plugin fautif ne doit pas emporter NewLabs.
pub fn fiches(chemin: &str) -> Result<Vec<Fiche>, String> {
    let m = module(chemin)?; let mut o = vec![]; unsafe { let mut fi: PFactoryInfo = std::mem::zeroed(); m.usine.getFactoryInfo(&mut fi); let maison = s8(&fi.vendor); let f2 = m.usine.cast::<IPluginFactory2>();
        for i in 0..m.usine.countClasses() { let mut c: PClassInfo = std::mem::zeroed(); if m.usine.getClassInfo(i, &mut c) != kResultOk || s8(&c.category) != "Audio Module Class" { continue; } let mut f = Fiche { cid: hexa(&c.cid), chemin: chemin.into(), nom: s8(&c.name), editeur: maison.clone(), ..Default::default() };
            if let Some(f2) = &f2 { let mut d: PClassInfo2 = std::mem::zeroed(); if f2.getClassInfo2(i, &mut d) == kResultOk { f.genre = s8(&d.subCategories); f.version = s8(&d.version); let v = s8(&d.vendor); if !v.is_empty() { f.editeur = v; } } } f.instrument = f.genre.split('|').any(|g| g == "Instrument"); o.push(f); } } Ok(o)
}
/// Dossiers où les plugins s'installent d'habitude.
pub fn dossiers() -> Vec<PathBuf> { let e = |k: &str| std::env::var_os(k).map(PathBuf::from); let mut v = vec![]; if cfg!(windows) { if let Some(p) = e("CommonProgramFiles") { v.push(p.join("VST3")); } if let Some(p) = e("LOCALAPPDATA") { v.push(p.join("Programs").join("Common").join("VST3")); } } else { if let Some(p) = e("HOME") { v.push(p.join(".vst3")); } v.push("/usr/lib/vst3".into()); } v }
/// Modules trouvés dans un dossier, sous-dossiers compris.
pub fn modules(d: &Path) -> Vec<PathBuf> { fn va(d: &Path, n: usize, o: &mut Vec<PathBuf>) { if n > 6 || o.len() > 4000 { return; } for e in std::fs::read_dir(d).into_iter().flatten().flatten() { let p = e.path(); if p.extension().is_some_and(|x| x.eq_ignore_ascii_case("vst3")) { if binaire(&p).is_some() { o.push(p); } } else if p.is_dir() { va(&p, n + 1, o); } } } let mut o = vec![]; va(d, 0, &mut o); o.sort(); o }

// ── Objets que l'hôte prête aux plugins ──
struct Flux { d: UnsafeCell<Vec<u8>>, p: Cell<usize> } impl Class for Flux { type Interfaces = (IBStream,); }
impl Flux { fn neuf(d: Vec<u8>) -> ComWrapper<Self> { ComWrapper::new(Self { d: UnsafeCell::new(d), p: Cell::new(0) }) } fn prend(&self) -> Vec<u8> { unsafe { std::mem::take(&mut *self.d.get()) } } }
impl IBStreamTrait for Flux {
    unsafe fn read(&self, b: *mut c_void, n: int32, lu: *mut int32) -> tresult { let d = &*self.d.get(); let p = self.p.get().min(d.len()); let k = (n.max(0) as usize).min(d.len() - p); std::ptr::copy_nonoverlapping(d.as_ptr().add(p), b as *mut u8, k); self.p.set(p + k); if !lu.is_null() { *lu = k as int32; } kResultOk }
    unsafe fn write(&self, b: *mut c_void, n: int32, ecrit: *mut int32) -> tresult { let d = &mut *self.d.get(); let (p, n) = (self.p.get(), n.max(0) as usize); if p + n > 64 << 20 { return kResultFalse; } if d.len() < p + n { d.resize(p + n, 0); } std::ptr::copy_nonoverlapping(b as *const u8, d.as_mut_ptr().add(p), n); self.p.set(p + n); if !ecrit.is_null() { *ecrit = n as int32; } kResultOk }
    unsafe fn seek(&self, o: int64, m: int32, r: *mut int64) -> tresult { let n = (*self.d.get()).len() as i64; let p = match m { 0 => o, 1 => self.p.get() as i64 + o, _ => n + o }.clamp(0, 64 << 20); self.p.set(p as usize); if !r.is_null() { *r = p; } kResultOk }
    unsafe fn tell(&self, r: *mut int64) -> tresult { if r.is_null() { return kInvalidArgument; } *r = self.p.get() as i64; kResultOk }
}
enum Val { I(i64), F(f64), S(Vec<TChar>), B(Vec<u8>) }
#[derive(Default)] struct Attributs(UnsafeCell<HashMap<Vec<u8>, Val>>); impl Class for Attributs { type Interfaces = (IAttributeList,); }
impl Attributs { unsafe fn met(&self, k: *const c_char, v: Val) -> tresult { if k.is_null() { return kInvalidArgument; } (*self.0.get()).insert(CStr::from_ptr(k).to_bytes().to_vec(), v); kResultOk } unsafe fn vois(&self, k: *const c_char) -> Option<&Val> { if k.is_null() { return None; } (*self.0.get()).get(CStr::from_ptr(k).to_bytes()) } }
impl IAttributeListTrait for Attributs {
    unsafe fn setInt(&self, k: IAttributeList_::AttrID, v: int64) -> tresult { self.met(k, Val::I(v)) } unsafe fn getInt(&self, k: IAttributeList_::AttrID, v: *mut int64) -> tresult { if let Some(Val::I(x)) = self.vois(k) { *v = *x; kResultOk } else { kResultFalse } }
    unsafe fn setFloat(&self, k: IAttributeList_::AttrID, v: f64) -> tresult { self.met(k, Val::F(v)) } unsafe fn getFloat(&self, k: IAttributeList_::AttrID, v: *mut f64) -> tresult { if let Some(Val::F(x)) = self.vois(k) { *v = *x; kResultOk } else { kResultFalse } }
    unsafe fn setString(&self, k: IAttributeList_::AttrID, s: *const TChar) -> tresult { let mut v = vec![]; let mut i = 0; while *s.add(i) != 0 && i < 1 << 20 { v.push(*s.add(i)); i += 1; } v.push(0); self.met(k, Val::S(v)) }
    unsafe fn getString(&self, k: IAttributeList_::AttrID, s: *mut TChar, n: uint32) -> tresult { if let Some(Val::S(x)) = self.vois(k) { let m = (n as usize / 2).min(x.len()); std::ptr::copy_nonoverlapping(x.as_ptr(), s, m); if m > 0 { *s.add(m - 1) = 0; } kResultOk } else { kResultFalse } }
    unsafe fn setBinary(&self, k: IAttributeList_::AttrID, d: *const c_void, n: uint32) -> tresult { self.met(k, Val::B(std::slice::from_raw_parts(d as *const u8, n as usize).to_vec())) }
    unsafe fn getBinary(&self, k: IAttributeList_::AttrID, d: *mut *const c_void, n: *mut uint32) -> tresult { if let Some(Val::B(x)) = self.vois(k) { *d = x.as_ptr() as *const c_void; *n = x.len() as u32; kResultOk } else { kResultFalse } }
}
struct Message { id: UnsafeCell<Vec<c_char>>, a: ComPtr<IAttributeList> } impl Class for Message { type Interfaces = (IMessage,); }
impl IMessageTrait for Message { unsafe fn getMessageID(&self) -> FIDString { (*self.id.get()).as_ptr() } unsafe fn setMessageID(&self, id: FIDString) { if !id.is_null() { *self.id.get() = CStr::from_ptr(id).to_bytes_with_nul().iter().map(|b| *b as c_char).collect(); } } unsafe fn getAttributes(&self) -> *mut IAttributeList { self.a.as_ptr() } }
struct Hote; impl Class for Hote { type Interfaces = (IHostApplication,); }
impl IHostApplicationTrait for Hote {
    unsafe fn getName(&self, n: *mut String128) -> tresult { pose16("NewLabs", &mut *n); kResultOk }
    unsafe fn createInstance(&self, _c: *mut TUID, i: *mut TUID, o: *mut *mut c_void) -> tresult {
        if i.is_null() || o.is_null() { return kInvalidArgument; } let attr = || ComWrapper::new(Attributs::default()).to_com_ptr::<IAttributeList>().unwrap();
        if *i == IMessage_iid { *o = ComWrapper::new(Message { id: UnsafeCell::new(vec![0]), a: attr() }).to_com_ptr::<IMessage>().unwrap().into_raw() as *mut c_void; kResultOk } else if *i == IAttributeList_iid { *o = attr().into_raw() as *mut c_void; kResultOk } else { *o = null_mut(); kNoInterface }
    }
}
fn hote() -> *mut FUnknown { struct H(ComPtr<FUnknown>); unsafe impl Send for H {} unsafe impl Sync for H {} static X: OnceLock<H> = OnceLock::new(); X.get_or_init(|| H(ComWrapper::new(Hote).to_com_ptr::<FUnknown>().unwrap())).0.as_ptr() }

/// Ce que le plugin signale quand on touche à ses réglages.
#[derive(Default)] pub struct Signaux { pub change: AtomicBool, pub latence: AtomicU32, pub relance: AtomicU32 }
struct Ecoute { tx: Sender<(u32, f64)>, s: Arc<Signaux> } impl Class for Ecoute { type Interfaces = (IComponentHandler, IComponentHandler2); }
impl IComponentHandlerTrait for Ecoute {
    unsafe fn beginEdit(&self, _i: ParamID) -> tresult { kResultOk } unsafe fn endEdit(&self, _i: ParamID) -> tresult { kResultOk }
    unsafe fn performEdit(&self, i: ParamID, v: ParamValue) -> tresult { let _ = self.tx.send((i, v)); self.s.change.store(true, Relaxed); kResultOk }
    unsafe fn restartComponent(&self, f: int32) -> tresult { self.s.relance.fetch_or(f as u32, Relaxed); self.s.change.store(true, Relaxed); kResultOk }
}
impl IComponentHandler2Trait for Ecoute { unsafe fn setDirty(&self, _s: TBool) -> tresult { self.s.change.store(true, Relaxed); kResultOk } unsafe fn requestOpenEditor(&self, _n: FIDString) -> tresult { kNotImplemented } unsafe fn startGroupEdit(&self) -> tresult { kResultOk } unsafe fn finishGroupEdit(&self) -> tresult { kResultOk } }

// Réglages et notes d'un bloc, relus sur place : rien n'est alloué sur le fil audio une fois lancé.
struct File { id: Cell<u32>, p: UnsafeCell<Vec<(int32, f64)>> } impl Class for File { type Interfaces = (IParamValueQueue,); }
impl IParamValueQueueTrait for File { unsafe fn getParameterId(&self) -> ParamID { self.id.get() } unsafe fn getPointCount(&self) -> int32 { (*self.p.get()).len() as int32 } unsafe fn getPoint(&self, i: int32, o: *mut int32, v: *mut ParamValue) -> tresult { let Some(x) = (&*self.p.get()).get(i as usize) else { return kInvalidArgument }; *o = x.0; *v = x.1; kResultOk } unsafe fn addPoint(&self, o: int32, v: ParamValue, i: *mut int32) -> tresult { let p = &mut *self.p.get(); if p.len() < p.capacity() { p.push((o, v)); } if !i.is_null() { *i = p.len() as int32 - 1; } kResultOk } }
struct Reglages { f: Vec<ComWrapper<File>>, q: Vec<ComPtr<IParamValueQueue>>, n: Cell<usize> } impl Class for Reglages { type Interfaces = (IParameterChanges,); }
impl Reglages {
    fn neuf(n: usize) -> ComWrapper<Self> { let f: Vec<_> = (0..n).map(|_| ComWrapper::new(File { id: Cell::new(0), p: UnsafeCell::new(Vec::with_capacity(16)) })).collect(); let q = f.iter().map(|x| x.to_com_ptr::<IParamValueQueue>().unwrap()).collect(); ComWrapper::new(Self { f, q, n: Cell::new(0) }) }
    fn vide(&self) { self.n.set(0); }
    fn met(&self, id: u32, v: f64) -> bool { let n = self.n.get(); let i = match (0..n).find(|i| self.f[*i].id.get() == id) { Some(i) => i, None => { if n >= self.f.len() { return false; } self.f[n].id.set(id); unsafe { (*self.f[n].p.get()).clear(); } self.n.set(n + 1); n } }; unsafe { let p = &mut *self.f[i].p.get(); p.clear(); p.push((0, v)); } true }
}
impl IParameterChangesTrait for Reglages { unsafe fn getParameterCount(&self) -> int32 { self.n.get() as int32 } unsafe fn getParameterData(&self, i: int32) -> *mut IParamValueQueue { if (i as usize) < self.n.get() { self.q[i as usize].as_ptr() } else { null_mut() } }
    unsafe fn addParameterData(&self, id: *const ParamID, i: *mut int32) -> *mut IParamValueQueue { if id.is_null() || !self.met(*id, 0.0) { return null_mut(); } let k = (0..self.n.get()).find(|k| self.f[*k].id.get() == *id).unwrap_or(0); (*self.f[k].p.get()).clear(); if !i.is_null() { *i = k as int32; } self.q[k].as_ptr() } }
struct Notes(UnsafeCell<Vec<Event>>); impl Class for Notes { type Interfaces = (IEventList,); }
impl IEventListTrait for Notes { unsafe fn getEventCount(&self) -> int32 { (*self.0.get()).len() as int32 } unsafe fn getEvent(&self, i: int32, e: *mut Event) -> tresult { match (&*self.0.get()).get(i as usize) { Some(x) => { *e = *x; kResultOk } None => kInvalidArgument } } unsafe fn addEvent(&self, e: *mut Event) -> tresult { let v = &mut *self.0.get(); if v.len() < v.capacity() { v.push(*e); } kResultOk } }

// ── Une instance ──
struct Voies { n: Vec<usize>, d: Vec<Vec<f32>>, p: Vec<Vec<*mut f32>>, b: Vec<AudioBusBuffers> }
impl Voies { fn neuf(n: Vec<usize>) -> Self { let mut d: Vec<Vec<f32>> = vec![]; let mut p = vec![]; for k in &n { let mut q = vec![]; for _ in 0..(*k).max(1) { d.push(vec![0.0; BLOCK]); q.push(d.last_mut().unwrap().as_mut_ptr()); } p.push(q); } let b = n.iter().zip(p.iter_mut()).map(|(k, q): (&usize, &mut Vec<*mut f32>)| AudioBusBuffers { numChannels: *k as int32, silenceFlags: 0, __field0: AudioBusBuffers__type0 { channelBuffers32: q.as_mut_ptr() } }).collect(); Self { n, d, p, b } } fn debut(&self, bus: usize) -> usize { self.n[..bus].iter().map(|k| (*k).max(1)).sum() } }
struct Dedans { comp: ComPtr<IComponent>, proc: ComPtr<IAudioProcessor>, ctl: Option<ComPtr<IEditController>>, separe: bool, entrees: Vec<usize>, sorties: Vec<usize>, evts: bool, sr: f64, hors_ligne: bool, s: Arc<Signaux>, tx: Sender<(u32, f64)>, rx: Mutex<Option<Receiver<(u32, f64)>>>, _m: Arc<Module> }
// Les moitiés respectent la règle du format : commande sur le fil principal, son sur un seul fil audio à la fois.
unsafe impl Send for Dedans {} unsafe impl Sync for Dedans {}
#[derive(Clone)] pub struct Instance { d: Arc<Dedans>, pub fiche: Fiche }
fn erreur(r: tresult, q: &str) -> Result<(), String> { if r == kResultOk { Ok(()) } else { Err(format!("Ce plugin a refusé {q}.")) } }
impl Instance {
    /// Fil principal seulement.
    pub fn neuve(fiche: &Fiche, sr: f64, hors_ligne: bool, etat: Option<&[u8]>) -> Result<Self, String> { unsafe {
        let m = module(&fiche.chemin)?; let cid = tuid(&fiche.cid).ok_or("identifiant illisible")?; fn cree<I: Interface>(m: &Module, cid: &TUID) -> Option<ComPtr<I>> { let mut o: *mut c_void = null_mut(); let r = unsafe { m.usine.createInstance(cid.as_ptr() as FIDString, I::IID.as_ptr() as FIDString, &mut o) }; if r != kResultOk { return None; } unsafe { ComPtr::from_raw(o as *mut I) } }
        if let Some(f3) = m.usine.cast::<IPluginFactory3>() { f3.setHostContext(hote()); }
        let comp = cree::<IComponent>(&m, &cid).ok_or("Ce plugin ne se crée pas.")?; erreur(comp.initialize(hote()), "de démarrer")?; let proc = comp.cast::<IAudioProcessor>().ok_or("Ce plugin ne traite pas le son.")?;
        let (ctl, separe) = match comp.cast::<IEditController>() { Some(c) => (Some(c), false), None => { let mut c: TUID = [0; 16]; let x = if comp.getControllerClassId(&mut c) == kResultOk { cree::<IEditController>(&m, &c) } else { None }; if let Some(x) = &x { x.initialize(hote()); } (x, true) } };
        let (tx, rx) = channel(); let s = Arc::new(Signaux::default()); if let Some(c) = &ctl { c.setComponentHandler(ComWrapper::new(Ecoute { tx: tx.clone(), s: s.clone() }).to_com_ptr::<IComponentHandler>().unwrap().into_raw()); }
        if separe { if let (Some(a), Some(b)) = (comp.cast::<IConnectionPoint>(), ctl.as_ref().and_then(|c| c.cast::<IConnectionPoint>())) { a.connect(b.as_ptr()); b.connect(a.as_ptr()); } }
        let i = Self::regle(Dedans { comp, proc, ctl, separe, entrees: vec![], sorties: vec![], evts: false, sr, hors_ligne, s, tx, rx: Mutex::new(Some(rx)), _m: m }, fiche, etat)?; Ok(i)
    } }
    unsafe fn regle(mut d: Dedans, fiche: &Fiche, etat: Option<&[u8]>) -> Result<Self, String> {
        let (a, ev) = (MediaTypes_::kAudio as MediaType, MediaTypes_::kEvent as MediaType); let (e, s) = (BusDirections_::kInput as BusDirection, BusDirections_::kOutput as BusDirection); let (ne, ns) = (d.comp.getBusCount(a, e), d.comp.getBusCount(a, s)); if ns < 1 { return Err("Ce plugin n’a pas de sortie audio.".into()); }
        // On demande de la stéréo partout ; un plugin qui préfère autre chose garde sa disposition.
        let arr = |n: i32, dir| -> Vec<SpeakerArrangement> { (0..n).map(|i| { let mut x = 0; if i == 0 || d.proc.getBusArrangement(dir, i, &mut x) != kResultOk { SpeakerArr::kStereo } else { x } }).collect() }; let (mut ae, mut as_) = (arr(ne, e), arr(ns, s)); d.proc.setBusArrangements(ae.as_mut_ptr(), ne, as_.as_mut_ptr(), ns);
        let lit = |n: i32, dir| -> Vec<usize> { (0..n).map(|i| { let mut b: BusInfo = std::mem::zeroed(); if d.comp.getBusInfo(a, dir, i, &mut b) == kResultOk { b.channelCount.clamp(0, 32) as usize } else { 0 } }).collect() }; let (x, y) = (lit(ne, e), lit(ns, s)); d.entrees = x; d.sorties = y; d.evts = d.comp.getBusCount(ev, e) > 0;
        let mode = if d.hors_ligne { ProcessModes_::kOffline } else { ProcessModes_::kRealtime } as int32; let mut st = ProcessSetup { processMode: mode, symbolicSampleSize: SymbolicSampleSizes_::kSample32 as int32, maxSamplesPerBlock: BLOCK as int32, sampleRate: d.sr }; if d.proc.canProcessSampleSize(st.symbolicSampleSize) != kResultOk { return Err("Ce plugin ne travaille pas en 32 bits flottants.".into()); } erreur(d.proc.setupProcessing(&mut st), "cette fréquence")?;
        for i in 0..ne { d.comp.activateBus(a, e, i, (i < 2) as TBool); } for i in 0..ns { d.comp.activateBus(a, s, i, (i == 0) as TBool); } if d.evts { d.comp.activateBus(ev, e, 0, 1); }
        let i = Self { d: Arc::new(d), fiche: fiche.clone() }; if let Some(b) = etat { i.remet(b); } erreur(i.d.comp.setActive(1), "de s’activer")?; i.d.s.latence.store(i.d.proc.getLatencySamples(), Relaxed); i.d.s.change.store(false, Relaxed); Ok(i)
    }
    /// État complet : celui du son, puis celui de la commande. Chacun est précédé de sa longueur.
    pub fn etat(&self) -> Vec<u8> { let un = |f: &dyn Fn(*mut IBStream) -> tresult| { let s = Flux::neuf(vec![]); let p = s.to_com_ptr::<IBStream>().unwrap(); if f(p.as_ptr()) == kResultOk { s.prend() } else { vec![] } }; let a = un(&|p| unsafe { self.d.comp.getState(p) }); let b = self.d.ctl.as_ref().filter(|_| self.d.separe).map_or(vec![], |c| un(&|p| unsafe { c.getState(p) })); let mut o = (a.len() as u32).to_le_bytes().to_vec(); o.extend(a); o.extend(b); o }
    fn remet(&self, b: &[u8]) { let Some(n) = b.get(..4).map(|x| u32::from_le_bytes(x.try_into().unwrap()) as usize) else { return }; let (Some(a), c) = (b.get(4..4 + n), b.get(4 + n..).unwrap_or(&[])) else { return }; let f = |d: &[u8]| Flux::neuf(d.to_vec()).to_com_ptr::<IBStream>().unwrap(); unsafe { if !a.is_empty() { self.d.comp.setState(f(a).as_ptr()); if let Some(x) = &self.d.ctl { x.setComponentState(f(a).as_ptr()); } } if let Some(x) = self.d.ctl.as_ref().filter(|_| self.d.separe && !c.is_empty()) { x.setState(f(c).as_ptr()); } } }
    /// Réglages visibles, `max` au plus.
    pub fn reglages(&self, max: usize) -> Vec<Reglage> { let Some(c) = &self.d.ctl else { return vec![] }; unsafe { (0..c.getParameterCount()).filter_map(|i| { let mut p: ParameterInfo = std::mem::zeroed(); if c.getParameterInfo(i, &mut p) != kResultOk || p.flags & (ParameterInfo_::ParameterFlags_::kIsHidden as i32 | ParameterInfo_::ParameterFlags_::kIsReadOnly as i32 | ParameterInfo_::ParameterFlags_::kIsBypass as i32 | ParameterInfo_::ParameterFlags_::kIsProgramChange as i32) != 0 { return None; } let v = c.getParamNormalized(p.id); Some(Reglage { id: p.id, nom: s16(&p.title), unite: s16(&p.units), v, def: p.defaultNormalizedValue, pas: p.stepCount, texte: self.texte(p.id, v) }) }).take(max).collect() } }
    pub fn texte(&self, id: u32, v: f64) -> String { let Some(c) = &self.d.ctl else { return String::new() }; let mut t: String128 = [0; 128]; if unsafe { c.getParamStringByValue(id, v, &mut t) } == kResultOk { s16(&t) } else { format!("{v:.2}") } }
    pub fn regle_un(&self, id: u32, v: f64) -> String { let v = v.clamp(0.0, 1.0); if let Some(c) = &self.d.ctl { unsafe { c.setParamNormalized(id, v); } } let _ = self.d.tx.send((id, v)); self.d.s.change.store(true, Relaxed); self.texte(id, v) }
    /// Vrai une fois si quelque chose a changé depuis la dernière question : il faut enregistrer l'état.
    pub fn change(&self) -> bool { let r = self.d.s.relance.swap(0, Relaxed); if r & (RestartFlags_::kLatencyChanged | RestartFlags_::kIoChanged | RestartFlags_::kReloadComponent) as u32 != 0 { self.d.s.latence.store(unsafe { self.d.proc.getLatencySamples() }, Relaxed); } self.d.s.change.swap(false, Relaxed) }
    pub fn commande(&self) -> Option<&ComPtr<IEditController>> { self.d.ctl.as_ref() }
    pub fn latence(&self) -> u32 { self.d.s.latence.load(Relaxed) }
    /// Encore posée sur une piste ?
    pub fn occupee(&self) -> bool { Arc::strong_count(&self.d) > 1 }
    /// La moitié son. Une seule sert à la fois ; en demander une autre quand la première est partie est permis.
    pub fn son(&self) -> Greffon { let d = self.d.clone(); let rx = d.rx.lock().ok().and_then(|mut r| r.take()); Greffon { e: Voies::neuf(d.entrees.clone()), s: Voies::neuf(d.sorties.clone()), r: Reglages::neuf(256), ro: Reglages::neuf(64), ev: ComWrapper::new(Notes(UnsafeCell::new(Vec::with_capacity(512)))), evo: ComWrapper::new(Notes(UnsafeCell::new(Vec::with_capacity(64)))), rx, parti: false, off: 0, t: 0, act: Vec::with_capacity(128), d, reste: None } }
}
impl Drop for Dedans { fn drop(&mut self) { unsafe { self.comp.setActive(0); if self.separe { if let (Some(a), Some(b)) = (self.comp.cast::<IConnectionPoint>(), self.ctl.as_ref().and_then(|c| c.cast::<IConnectionPoint>())) { a.disconnect(b.as_ptr()); b.disconnect(a.as_ptr()); } } if let Some(c) = &self.ctl { c.setComponentHandler(null_mut()); if self.separe { c.terminate(); } } self.comp.terminate(); } } }

/// Moitié audio d'un plugin : un effet de la chaîne, ou l'instrument d'une piste.
pub struct Greffon { d: Arc<Dedans>, e: Voies, s: Voies, r: ComWrapper<Reglages>, ro: ComWrapper<Reglages>, ev: ComWrapper<Notes>, evo: ComWrapper<Notes>, rx: Option<Receiver<(u32, f64)>>, parti: bool, off: i32, t: i64, act: Vec<u8>, reste: Option<(u32, f64)> }
unsafe impl Send for Greffon {}
impl Greffon {
    fn note(&mut self, on: bool, n: u8, v: f32) { let mut e: Event = unsafe { std::mem::zeroed() }; e.sampleOffset = self.off.clamp(0, BLOCK as i32 - 1); e.flags = 0; if on { e.r#type = EventTypes_::kNoteOnEvent as u16; e.__field0.noteOn = NoteOnEvent { channel: 0, pitch: n as i16, tuning: 0.0, velocity: v.clamp(0.01, 1.0), length: 0, noteId: -1 }; if self.act.len() < 128 && !self.act.contains(&n) { self.act.push(n); } } else { e.r#type = EventTypes_::kNoteOffEvent as u16; e.__field0.noteOff = NoteOffEvent { channel: 0, pitch: n as i16, velocity: 0.0, noteId: -1, tuning: 0.0 }; self.act.retain(|x| *x != n); } unsafe { let v = &mut *self.ev.0.get(); if v.len() < v.capacity() { v.push(e); } } }
    fn bloc(&mut self, l: &mut [f32], r: &mut [f32], c: &Ctx) { unsafe {
        let n = l.len().min(BLOCK); if !self.parti { self.d.proc.setProcessing(1); self.parti = true; }
        for d in self.e.d.iter_mut() { d[..n].fill(0.0); } if let Some(k) = self.e.n.first().copied() { if k == 1 { for i in 0..n { self.e.d[0][i] = (l[i] + r[i]) * 0.5; } } else if k > 1 { self.e.d[0][..n].copy_from_slice(&l[..n]); self.e.d[1][..n].copy_from_slice(&r[..n]); } }
        if let (Some(k), Some((a, b))) = (self.e.n.get(1).copied(), c.sc) { let o = self.e.debut(1); if k > 1 { self.e.d[o][..n].copy_from_slice(&a[..n]); self.e.d[o + 1][..n].copy_from_slice(&b[..n]); } else if k == 1 { for i in 0..n { self.e.d[o][i] = (a[i] + b[i]) * 0.5; } } }
        for d in self.s.d.iter_mut() { d[..n].fill(0.0); } for b in self.s.b.iter_mut().chain(self.e.b.iter_mut()) { b.silenceFlags = 0; }
        let mut recu = false; self.r.vide(); self.ro.vide(); (*self.evo.0.get()).clear(); if let Some((i, v)) = self.reste.take() { self.r.met(i, v); recu = true; } if let Some(rx) = &self.rx { while let Ok((i, v)) = rx.try_recv() { recu = true; if !self.r.met(i, v) { self.reste = Some((i, v)); break; } } }
        let mut x: ProcessContext = std::mem::zeroed(); x.state = (StatesAndFlags_::kTempoValid | StatesAndFlags_::kTimeSigValid | StatesAndFlags_::kProjectTimeMusicValid | StatesAndFlags_::kBarPositionValid | StatesAndFlags_::kContTimeValid) as u32 | if c.playing { StatesAndFlags_::kPlaying as u32 } else { 0 }; x.sampleRate = self.d.sr; x.tempo = c.bpm as f64; x.timeSigNumerator = 4; x.timeSigDenominator = 4; x.projectTimeMusic = c.beat; x.barPositionMusic = (c.beat / 4.0).floor() * 4.0; x.projectTimeSamples = (c.beat * 60.0 / c.bpm.max(1.0) as f64 * self.d.sr).round() as i64; x.continousTimeSamples = self.t; self.t += n as i64;
        let (ri, ro, ei, eo) = (self.r.as_com_ref::<IParameterChanges>().unwrap(), self.ro.as_com_ref::<IParameterChanges>().unwrap(), self.ev.as_com_ref::<IEventList>().unwrap(), self.evo.as_com_ref::<IEventList>().unwrap());
        let mut p = ProcessData { processMode: if self.d.hors_ligne { ProcessModes_::kOffline } else { ProcessModes_::kRealtime } as i32, symbolicSampleSize: SymbolicSampleSizes_::kSample32 as i32, numSamples: n as i32, numInputs: self.e.n.len() as i32, numOutputs: self.s.n.len() as i32, inputs: if self.e.b.is_empty() { null_mut() } else { self.e.b.as_mut_ptr() }, outputs: self.s.b.as_mut_ptr(), inputParameterChanges: ri.as_ptr(), outputParameterChanges: ro.as_ptr(), inputEvents: ei.as_ptr(), outputEvents: eo.as_ptr(), processContext: &mut x };
        let ok = self.d.proc.process(&mut p); /* L'état lu avant que le plugin ait reçu le réglage est l'ancien : on le fait relire. */ if recu { self.d.s.change.store(true, Relaxed); } (*self.ev.0.get()).clear(); self.off = 0; debug_assert!(!self.s.p.is_empty()); if ok != kResultOk && ok != kResultFalse { return; } let k = self.s.n[0]; if k == 0 { return; } l[..n].copy_from_slice(&self.s.d[0][..n]); r[..n].copy_from_slice(&self.s.d[if k > 1 { 1 } else { 0 }][..n]);
    } }
}
impl Fx for Greffon { fn set(&mut self, _i: usize, _v: f32) {} fn run(&mut self, l: &mut [f32], r: &mut [f32], c: &Ctx) { self.bloc(l, r, c) } fn lat(&self) -> usize { (self.d.s.latence.load(Relaxed) as usize).min(4000) } fn full(&self) -> bool { true } }
impl ExtInst for Greffon { fn on(&mut self, n: u8, v: f32) { self.note(true, n, v) } fn off(&mut self, n: u8) { self.note(false, n, 0.0) } fn all_off(&mut self) { for n in std::mem::take(&mut self.act) { self.note(false, n, 0.0); } self.act.reserve(128); } fn a(&mut self, i: usize) { self.off = i as i32; } fn run(&mut self, l: &mut [f32], r: &mut [f32], c: &Ctx) { let (mut a, mut b) = ([0f32; BLOCK], [0f32; BLOCK]); let n = l.len(); self.bloc(&mut a[..n], &mut b[..n], c); for i in 0..n { if a[i].is_finite() && b[i].is_finite() { l[i] += a[i]; r[i] += b[i]; } } } fn lat(&self) -> usize { (self.d.s.latence.load(Relaxed) as usize).min(4000) } }
impl Drop for Greffon { fn drop(&mut self) { if self.parti { unsafe { self.d.proc.setProcessing(0); } } if let (Some(rx), Ok(mut r)) = (self.rx.take(), self.d.rx.lock()) { *r = Some(rx); } } }

/// Les plugins ouverts, par numéro. Tout se fait sur le fil principal, sauf `greffe`.
#[derive(Default)] pub struct Registre { m: HashMap<u32, Instance>, n: u32, partis: Vec<Instance> }
impl Registre {
    pub fn charge(&mut self, f: &Fiche, sr: f64, hors_ligne: bool, etat: Option<&[u8]>) -> Result<u32, String> { self.balaie(); let i = Instance::neuve(f, sr, hors_ligne, etat)?; self.n += 1; self.m.insert(self.n, i); Ok(self.n) }
    pub fn vois(&self, n: u32) -> Option<&Instance> { self.m.get(&n) }
    pub fn tous(&self) -> impl Iterator<Item = (&u32, &Instance)> { self.m.iter() }
    /// Le plugin n'est détruit qu'une fois rendu par le fil audio.
    pub fn libere(&mut self, n: u32) { if let Some(i) = self.m.remove(&n) { self.partis.push(i); } self.balaie(); }
    pub fn balaie(&mut self) { self.partis.retain(|i| i.occupee()); }
    pub fn vide(&mut self) { let m = std::mem::take(&mut self.m); self.partis.extend(m.into_values()); self.balaie(); }
    pub fn greffe(&self, n: u32) -> Option<Box<Greffon>> { self.m.get(&n).map(|i| Box::new(i.son())) }
}

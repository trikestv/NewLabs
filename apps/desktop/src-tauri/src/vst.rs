//! Plugins VST3 dans l'application : liste, ouverture, réglages, état, fenêtre. Le travail est dans `packages/natif/src/vst.rs`.
//! La page ne donne jamais un chemin : elle choisit dans la liste trouvée sur l'ordinateur. Un plugin se crée et se détruit sur le fil principal.
use crate::{son::Son, sounds}; use newlabs_natif::vst::{self, Fiche, Registre}; use serde::{Deserialize, Serialize}; use serde_json::{json, Value}; use std::{collections::BTreeMap, path::{Path, PathBuf}, process::{Command, Stdio}, sync::{atomic::{AtomicU32, Ordering::Relaxed}, mpsc::channel, Arc, Mutex}, time::{Duration, Instant}}; use tauri::{ipc::Response, AppHandle, Manager, State}; use tauri_plugin_dialog::DialogExt;
#[derive(Default)] pub struct Vst { pub r: Arc<Mutex<Registre>>, fait: AtomicU32, total: AtomicU32, un: Mutex<()> }
/// Un module déjà lu : inutile de le relancer tant que son fichier n'a pas changé.
#[derive(Clone, Default, Serialize, Deserialize)] struct Lu { date: u64, fiches: Vec<Fiche>, erreur: String }
fn e<E: ToString>(x: E) -> String { x.to_string() }
fn conf(app: &AppHandle, f: &str) -> Result<PathBuf, String> { Ok(app.path().app_config_dir().map_err(e)?.join(f)) }
fn cache(app: &AppHandle) -> BTreeMap<String, Lu> { conf(app, "plugins.json").ok().and_then(|f| std::fs::read(f).ok()).and_then(|b| serde_json::from_slice(&b).ok()).unwrap_or_default() }
fn tous(app: &AppHandle) -> Result<Vec<(PathBuf, bool)>, String> { let mut v: Vec<_> = vst::dossiers().into_iter().map(|d| (d, false)).collect(); v.extend(sounds::load(&conf(app, "plugins-dossiers.txt")?).into_iter().map(|d| (d, true))); Ok(v) }
fn vue(app: &AppHandle) -> Result<Value, String> { let c = cache(app); let f: Vec<&Fiche> = c.values().flat_map(|l| &l.fiches).collect(); let x: Vec<_> = c.iter().filter(|(_, l)| !l.erreur.is_empty()).map(|(p, l)| json!({ "chemin": p, "erreur": l.erreur })).collect(); Ok(json!({ "plugins": f, "refus": x, "dossiers": tous(app)?.into_iter().map(|(d, a)| json!({ "chemin": d.to_string_lossy(), "ajoute": a, "la": d.is_dir() })).collect::<Vec<_>>() })) }
fn date(p: &Path) -> u64 { std::fs::metadata(p).and_then(|m| m.modified()).ok().and_then(|t| t.duration_since(std::time::UNIX_EPOCH).ok()).map_or(0, |d| d.as_secs()) }

/// Appelé par `main` avant l'interface : lit un seul module, écrit le résultat, et s'arrête. Un plugin qui plante n'emporte que ce programme-là.
pub fn a_part() -> bool { let a: Vec<String> = std::env::args().collect(); if a.get(1).map(String::as_str) != Some("--lis-plugin") { return false; } let c = a.get(2).cloned().unwrap_or_default(); let v = match vst::fiches(&c) { Ok(f) => json!({ "f": f }), Err(x) => json!({ "e": x }) }; println!("\nNEWLABS{v}"); use std::io::Write; let _ = std::io::stdout().flush(); std::process::exit(0) }
fn lit(c: &str) -> Lu {
    let non = |m: &str| Lu { erreur: m.into(), ..Default::default() }; let Ok(moi) = std::env::current_exe() else { return non("lecture impossible") }; let mut k = Command::new(moi); k.args(["--lis-plugin", c]).stdin(Stdio::null()).stdout(Stdio::piped()).stderr(Stdio::null()); #[cfg(windows)] { use std::os::windows::process::CommandExt; k.creation_flags(0x0800_0000); } let Ok(mut p) = k.spawn() else { return non("lecture impossible") };
    let t = Instant::now(); let mut s = p.stdout.take(); let fil = std::thread::spawn(move || { use std::io::Read; let mut b = vec![]; if let Some(s) = &mut s { let _ = s.take(8 << 20).read_to_end(&mut b); } String::from_utf8_lossy(&b).into_owned() });
    loop { match p.try_wait() { Ok(Some(_)) => break, Ok(None) if t.elapsed() < Duration::from_secs(40) => std::thread::sleep(Duration::from_millis(20)), _ => { let _ = p.kill(); let _ = p.wait(); return non("ce plugin ne répond pas"); } } }
    let o = fil.join().unwrap_or_default(); let Some(v) = o.lines().rev().find_map(|l| l.strip_prefix("NEWLABS")).and_then(|l| serde_json::from_str::<Value>(l).ok()) else { return non("ce plugin s’est arrêté pendant la lecture") }; match serde_json::from_value(v["f"].clone()) { Ok(fiches) => Lu { fiches, ..Default::default() }, Err(_) => non(v["e"].as_str().unwrap_or("illisible")) }
}
/// Liste connue, ou recherche dans les dossiers si `cherche`. Seuls les fichiers nouveaux ou changés sont relus.
#[tauri::command]
pub async fn vst_liste(app: AppHandle, st: State<'_, Vst>, cherche: bool, tout: bool) -> Result<Value, String> {
    if !cherche { return vue(&app); } let Ok(_un) = st.un.try_lock() else { return Err("La recherche est déjà en cours.".into()) }; let vieux = if tout { BTreeMap::new() } else { cache(&app) }; let mut m: Vec<PathBuf> = tous(&app)?.iter().flat_map(|(d, _)| vst::modules(d)).collect(); m.sort(); m.dedup(); st.fait.store(0, Relaxed); st.total.store(m.len() as u32, Relaxed); let mut c = BTreeMap::new();
    for p in m { let k = p.to_string_lossy().into_owned(); let d = date(&p); let l = match vieux.get(&k) { Some(l) if l.date == d && l.erreur.is_empty() => l.clone(), _ => Lu { date: d, ..lit(&k) } }; c.insert(k, l); st.fait.fetch_add(1, Relaxed); } let f = conf(&app, "plugins.json")?; if let Some(d) = f.parent() { let _ = std::fs::create_dir_all(d); } std::fs::write(f, serde_json::to_vec(&c).map_err(e)?).map_err(e)?; st.total.store(0, Relaxed); vue(&app)
}
#[tauri::command] pub fn vst_avance(st: State<'_, Vst>) -> (u32, u32) { (st.fait.load(Relaxed), st.total.load(Relaxed)) }
#[tauri::command]
pub async fn vst_dossier(app: AppHandle, retire: Option<String>) -> Result<Value, String> {
    let f = conf(&app, "plugins-dossiers.txt")?; let mut d = sounds::load(&f); match retire { Some(r) => d.retain(|x| x.to_string_lossy() != r.as_str()), None => if let Some(n) = app.dialog().file().blocking_pick_folders() { sounds::add(&mut d, n.into_iter().filter_map(|p| p.into_path().ok())); } } sounds::save(&f, &d).map_err(e)?; vue(&app)
}
fn principal<T: Send + 'static>(app: &AppHandle, f: impl FnOnce() -> T + Send + 'static) -> Result<T, String> { let (tx, rx) = channel(); app.run_on_main_thread(move || { let _ = tx.send(f()); }).map_err(e)?; rx.recv_timeout(Duration::from_secs(90)).map_err(|_| "Ce plugin ne répond pas.".to_string()) }
/// Ouvre un plugin de la liste, avec son état enregistré. Renvoie son numéro.
#[tauri::command]
pub async fn vst_charge(app: AppHandle, st: State<'_, Vst>, cid: String, chemin: String, sr: f64, hors_ligne: bool, etat: Option<String>) -> Result<Value, String> {
    let c = cache(&app); let t: Vec<&Fiche> = c.values().flat_map(|l| &l.fiches).filter(|f| f.cid == cid).collect(); let f = t.iter().find(|f| f.chemin == chemin).or(t.first()).map(|f| (*f).clone()).ok_or("Ce plugin n’est pas sur cet ordinateur.")?; if !(8000.0..=384000.0).contains(&sr) { return Err("fréquence refusée".into()); }
    let etat = etat.and_then(|s| { use base64::Engine; base64::engine::general_purpose::STANDARD.decode(s).ok() }); let r = st.r.clone(); principal(&app, move || { let mut r = r.lock().map_err(e)?; let n = r.charge(&f, sr, hors_ligne, etat.as_deref())?; let i = r.vois(n).ok_or("plugin perdu")?; Ok(json!({ "num": n, "latence": i.latence(), "fenetre": i.commande().is_some() && cfg!(windows) })) })?
}
#[tauri::command]
pub async fn vst_libere(app: AppHandle, st: State<'_, Vst>, num: u32) -> Result<(), String> { let r = st.r.clone(); principal(&app, move || { #[cfg(windows)] newlabs_natif::fenetre::ferme(num); if let Ok(mut r) = r.lock() { r.libere(num); } }) }
#[tauri::command]
pub async fn vst_reglages(app: AppHandle, st: State<'_, Vst>, num: u32) -> Result<Vec<vst::Reglage>, String> { let r = st.r.clone(); principal(&app, move || r.lock().ok().and_then(|r| r.vois(num).map(|i| i.reglages(400))).unwrap_or_default()) }
#[tauri::command]
pub async fn vst_regle(app: AppHandle, st: State<'_, Vst>, num: u32, id: u32, v: f64) -> Result<String, String> { let r = st.r.clone(); principal(&app, move || r.lock().ok().and_then(|r| r.vois(num).map(|i| i.regle_un(id, v))).unwrap_or_default()) }
#[tauri::command]
pub async fn vst_etat(app: AppHandle, st: State<'_, Vst>, num: u32) -> Result<Response, String> { let r = st.r.clone(); principal(&app, move || r.lock().ok().and_then(|r| r.vois(num).map(|i| i.etat())).unwrap_or_default()).map(Response::new) }
/// Numéros des plugins dont un réglage a bougé depuis la dernière question.
#[tauri::command]
pub async fn vst_changes(app: AppHandle, st: State<'_, Vst>) -> Result<Vec<u32>, String> { let r = st.r.clone(); principal(&app, move || r.lock().map(|mut r| { r.balaie(); r.tous().filter(|(_, i)| i.change()).map(|(n, _)| *n).collect() }).unwrap_or_default()) }
#[tauri::command]
pub async fn vst_fenetre(app: AppHandle, st: State<'_, Vst>, num: u32, titre: String) -> Result<(), String> {
    #[cfg(windows)] { let r = st.r.clone(); let h = app.get_webview_window("main").and_then(|w| w.hwnd().ok()).map_or(0, |h| h.0 as isize); principal(&app, move || { let i = r.lock().map_err(e)?.vois(num).cloned().ok_or("Ce plugin est fermé.")?; newlabs_natif::fenetre::ouvre(num, &i, h, &titre) })? }
    #[cfg(not(windows))] { let _ = (app, st, num, titre); Err("Fenêtre disponible seulement sous Windows.".into()) }
}
/// Avant de fermer l'application : fenêtres, moteur, puis plugins, dans cet ordre.
pub fn fin(app: &AppHandle) { #[cfg(windows)] newlabs_natif::fenetre::ferme_tout(); app.state::<Son>().arrete(); if let Ok(mut r) = app.state::<Vst>().r.lock() { r.vide(); } }

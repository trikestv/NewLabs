//! Mise à jour de l'application au lancement. La recherche et le téléchargement sont dans `packages/natif/src/maj.rs`, l'écran dans `apps/web/src/Maj.tsx`.
//! Installée, elle lance le setup de la nouvelle version, qui la remplace et la rouvre. Portable, elle échange son propre fichier.
use newlabs_natif::maj::{cherche, deballe, intact, prend, Neuve, LISTE}; use serde_json::{json, Value}; use std::{fs, path::{Path, PathBuf}, process::Command, sync::{atomic::{AtomicBool, AtomicU64, Ordering::Relaxed}, Arc, Mutex}, thread}; use tauri::{AppHandle, Manager, State};
type Fin = Arc<Mutex<Option<Result<PathBuf, String>>>>;
#[derive(Default)] pub struct Maj { n: Mutex<Option<Neuve>>, recu: Arc<AtomicU64>, stop: Arc<AtomicBool>, encours: Arc<AtomicBool>, fin: Fin }
fn e<E: ToString>(x: E) -> String { x.to_string() }
/// Le setup pose « uninstall.exe » à côté de l'application : sans lui, c'est la version portable.
fn portable() -> bool { !std::env::current_exe().ok().and_then(|x| Some(x.parent()?.join("uninstall.exe"))).is_some_and(|f| f.exists()) }
fn dossier(app: &AppHandle) -> Result<PathBuf, String> { Ok(app.path().app_local_data_dir().map_err(e)?.join("maj")) }
/// Version déjà tentée et nombre d'essais : une installation qui échoue ne doit pas recommencer sans fin à chaque lancement.
fn essais(d: &Path, v: &str) -> u64 { fs::read_to_string(d.join("essai.json")).ok().and_then(|t| serde_json::from_str::<Value>(&t).ok()).filter(|x| x["v"] == v).and_then(|x| x["fois"].as_u64()).unwrap_or(0) }
fn ancien(x: &Path) -> PathBuf { x.with_extension("ancien.exe") }

/// La nouvelle version, s'il y en a une. `pret` : déjà téléchargée. `rate` : deux installations n'ont pas abouti.
#[tauri::command]
pub async fn maj_cherche(app: AppHandle, st: State<'_, Maj>) -> Result<Option<Value>, String> {
    if cfg!(debug_assertions) || !cfg!(windows) { return Ok(None); } if let Ok(x) = std::env::current_exe() { let _ = fs::remove_file(ancien(&x)); } let d = dossier(&app)?; let p = portable();
    let source = std::env::var("NEWLABS_ESSAI_MAJ").unwrap_or_else(|_| LISTE.into()); let ici = app.package_info().version.to_string(); let Some(n) = cherche(&source, if p { "NewLabs-portable.zip" } else { "NewLabs-Setup.exe" }, &ici)? else { let _ = fs::remove_dir_all(&d); return Ok(None); };
    let nom = format!("NewLabs-{}.", n.v); let mut pret = false; for f in fs::read_dir(&d).into_iter().flatten().flatten() { let x = f.file_name().to_string_lossy().into_owned(); if x == "essai.json" { continue; } if x.starts_with(&nom) { pret |= !x.ends_with(".partiel"); } else { let _ = fs::remove_file(f.path()); } }
    let r = json!({ "v": n.v, "taille": n.taille, "pret": pret, "rate": essais(&d, &n.v) >= 2, "portable": p }); *st.n.lock().map_err(e)? = Some(n); Ok(Some(r))
}
/// Lance le téléchargement. Rappelé pendant qu'il tourne, il ne fait rien.
#[tauri::command]
pub fn maj_prend(app: AppHandle, st: State<'_, Maj>) -> Result<(), String> {
    let n = st.n.lock().map_err(e)?.clone().ok_or("aucune mise à jour")?; if st.encours.swap(true, Relaxed) { return Ok(()); } let d = dossier(&app)?; *st.fin.lock().map_err(e)? = None; let (recu, stop, encours, fin) = (st.recu.clone(), st.stop.clone(), st.encours.clone(), st.fin.clone()); recu.store(0, Relaxed);
    thread::spawn(move || { let r = prend(&n, &d, if portable() { "zip" } else { "exe" }, &recu, &stop); if let Ok(mut f) = fin.lock() { *f = Some(r); } encours.store(false, Relaxed); }); Ok(())
}
#[tauri::command]
pub fn maj_avance(st: State<'_, Maj>) -> Result<Value, String> { let f = st.fin.lock().map_err(e)?; Ok(json!({ "recu": st.recu.load(Relaxed), "fini": matches!(&*f, Some(Ok(_))), "err": match &*f { Some(Err(x)) => x.as_str(), _ => "" } })) }
/// Installe et rouvre. L'application se ferme : la page a déjà enregistré le projet.
#[tauri::command]
pub async fn maj_installe(app: AppHandle, st: State<'_, Maj>) -> Result<(), String> {
    let n = st.n.lock().map_err(e)?.clone().ok_or("aucune mise à jour")?; let f = match &*st.fin.lock().map_err(e)? { Some(Ok(f)) => f.clone(), _ => return Err("pas encore téléchargée".into()) }; if !intact(&f, &n) { let _ = fs::remove_file(&f); return Err("empreinte".into()); }
    let d = dossier(&app)?; fs::write(d.join("essai.json"), json!({ "v": n.v, "fois": essais(&d, &n.v) + 1 }).to_string()).map_err(e)?;
    if portable() { echange(&deballe(&f, "NewLabs.exe")?)?; } else { Command::new(&f).args(["/P", "/R", "/UPDATE"]).current_dir(std::env::temp_dir()).spawn().map_err(e)?; } app.exit(0); Ok(())
}
/// Windows laisse renommer un programme qui tourne : l'ancien est mis de côté, le nouveau prend sa place et démarre. L'ancien est effacé au lancement suivant.
fn echange(neuf: &[u8]) -> Result<(), String> {
    if !neuf.starts_with(b"MZ") { return Err("archive illisible".into()); } let x = std::env::current_exe().map_err(e)?; let (v, p) = (ancien(&x), x.with_extension("neuf.exe")); let _ = fs::remove_file(&v); fs::write(&p, neuf).map_err(|q| { let _ = fs::remove_file(&p); e(q) })?;
    if let Err(q) = fs::rename(&x, &v) { let _ = fs::remove_file(&p); return Err(e(q)); } if let Err(q) = fs::rename(&p, &x).and_then(|_| Command::new(&x).args([APRES, &std::process::id().to_string()]).spawn()) { let _ = fs::remove_file(&x); let _ = fs::rename(&v, &x); return Err(e(q)); } Ok(())
}
const APRES: &str = "--apres-maj";
/// Après un échange, attend que l'ancienne version soit fermée : les deux ne doivent pas ouvrir les projets en même temps.
pub fn attend() { let a: Vec<String> = std::env::args().collect(); if a.get(1).map(String::as_str) != Some(APRES) { return; } let Some(_pid) = a.get(2).and_then(|p| p.parse::<u32>().ok()) else { return };
    #[cfg(windows)] unsafe { use windows::Win32::{Foundation::CloseHandle, System::Threading::{OpenProcess, WaitForSingleObject, PROCESS_SYNCHRONIZE}}; if let Ok(h) = OpenProcess(PROCESS_SYNCHRONIZE, false, _pid) { WaitForSingleObject(h, 10_000); let _ = CloseHandle(h); } } }

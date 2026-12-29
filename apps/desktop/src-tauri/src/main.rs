// Pas de console en version finale sous Windows.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]
mod maj; mod place; mod ouvre; mod plugin; mod reseau; mod separe; mod son; mod sounds; mod vst;
use std::{fs::File, io::Write, path::PathBuf, sync::Mutex};
use tauri::{ipc::{InvokeBody, Request, Response}, AppHandle, Manager, State};
use tauri_plugin_dialog::DialogExt;

/// Ouvre « Enregistrer sous » et écrit le fichier choisi. Renvoie son chemin, ou None si l'utilisateur annule.
#[tauri::command]
async fn save_file(app: AppHandle, request: Request<'_>) -> Result<Option<String>, String> {
    let name = request.headers().get("x-name").and_then(|v| v.to_str().ok()).unwrap_or("NewLabs");
    let name = percent_encoding::percent_decode_str(name).decode_utf8_lossy().into_owned();
    let data = match request.body() { InvokeBody::Raw(b) => b.clone(), _ => return Err("données invalides".into()) };
    let ext = name.rsplit('.').next().unwrap_or("").to_string();
    let path = app.dialog().file().set_file_name(&name).add_filter(ext.to_uppercase(), &[ext.as_str()]).blocking_save_file();
    match path.and_then(|p| p.into_path().ok()) {
        Some(p) => { std::fs::write(&p, data).map_err(|e| e.to_string())?; Ok(Some(p.display().to_string())) }
        None => Ok(None),
    }
}

/// Fichier en cours d'écriture morceau par morceau : un ZIP de pistes peut dépasser 500 Mo.
#[derive(Default)]
struct Saving(Mutex<Option<File>>);

/// Ouvre « Enregistrer sous » et prépare le fichier. Renvoie son chemin, ou None si l'utilisateur annule.
#[tauri::command]
async fn save_open(app: AppHandle, st: State<'_, Saving>, name: String) -> Result<Option<String>, String> {
    let ext = name.rsplit('.').next().unwrap_or("").to_string();
    let path = app.dialog().file().set_file_name(&name).add_filter(ext.to_uppercase(), &[ext.as_str()]).blocking_save_file();
    let Some(p) = path.and_then(|p| p.into_path().ok()) else { return Ok(None) };
    *st.0.lock().map_err(|e| e.to_string())? = Some(File::create(&p).map_err(|e| e.to_string())?);
    Ok(Some(p.display().to_string()))
}

#[tauri::command]
fn save_chunk(st: State<'_, Saving>, request: Request<'_>) -> Result<(), String> {
    let InvokeBody::Raw(b) = request.body() else { return Err("données invalides".into()) };
    st.0.lock().map_err(|e| e.to_string())?.as_mut().ok_or("aucun fichier ouvert")?.write_all(b).map_err(|e| e.to_string())
}

#[tauri::command]
fn save_close(st: State<'_, Saving>) -> Result<(), String> { st.0.lock().map_err(|e| e.to_string())?.take().ok_or("aucun fichier ouvert")?.flush().map_err(|e| e.to_string()) }

fn list(app: &AppHandle) -> Result<PathBuf, String> { Ok(app.path().app_config_dir().map_err(|e| e.to_string())?.join("dossiers.txt")) }
/// Dossiers de sons : chemin, et vrai s'il existe encore (disque débranché, dossier déplacé…).
fn view(dirs: &[PathBuf]) -> Vec<(String, bool)> { dirs.iter().map(|d| (d.to_string_lossy().into_owned(), d.is_dir())).collect() }

#[tauri::command]
fn sound_folders(app: AppHandle) -> Result<Vec<(String, bool)>, String> { Ok(view(&sounds::load(&list(&app)?))) }

/// Demande un ou plusieurs dossiers et les ajoute à la liste.
#[tauri::command]
async fn add_sound_folders(app: AppHandle) -> Result<Vec<(String, bool)>, String> {
    let f = list(&app)?; let mut dirs = sounds::load(&f);
    if let Some(new) = app.dialog().file().blocking_pick_folders() { sounds::add(&mut dirs, new.into_iter().filter_map(|p| p.into_path().ok())); sounds::save(&f, &dirs).map_err(|e| e.to_string())?; }
    Ok(view(&dirs))
}

/// Retire un dossier de la liste. Les fichiers ne sont pas touchés.
#[tauri::command]
fn remove_sound_folder(app: AppHandle, path: String) -> Result<Vec<(String, bool)>, String> {
    let f = list(&app)?; let mut dirs = sounds::load(&f); dirs.retain(|d| d.to_string_lossy() != path.as_str()); sounds::save(&f, &dirs).map_err(|e| e.to_string())?; Ok(view(&dirs))
}

#[tauri::command]
async fn scan_sound_folder(app: AppHandle, path: String) -> Result<Vec<(String, u64)>, String> {
    let dirs = sounds::load(&list(&app)?); let d = dirs.into_iter().find(|d| d.to_string_lossy() == path.as_str()).ok_or("dossier inconnu")?; Ok(sounds::scan(&d))
}

#[tauri::command]
async fn read_sound(app: AppHandle, dir: String, path: String) -> Result<Response, String> {
    let p = sounds::resolve(&sounds::load(&list(&app)?), &dir, &path)?; std::fs::read(p).map(Response::new).map_err(|e| e.to_string())
}

/// Petit écran : la fenêtre prévue déborderait. Elle est ramenée à neuf dixièmes de la place libre, puis s'ouvre agrandie.
fn tient(w: &tauri::WebviewWindow) { let Ok(Some(m)) = w.current_monitor() else { return }; let (k, z) = (m.scale_factor(), m.work_area().size); let (l, h) = (z.width as f64 / k, z.height as f64 / k); if l < 1380.0 || h < 860.0 { let _ = w.set_size(tauri::LogicalSize::new((l * 0.9).clamp(720.0, 1360.0), (h * 0.9).clamp(520.0, 840.0))); let _ = w.center(); let _ = w.maximize(); } }

/// Donne à la barre des tâches et à Alt+Tab la grande icône rangée dans l'exe (Tauri ne règle que la petite).
#[cfg(windows)]
fn big_icon(w: &tauri::WebviewWindow) {
    use windows::{core::PCWSTR, Win32::{Foundation::{LPARAM, WPARAM}, System::LibraryLoader::GetModuleHandleW, UI::WindowsAndMessaging::{LoadImageW, SendMessageW, ICON_BIG, IMAGE_ICON, LR_SHARED, WM_SETICON}}};
    let Ok(h) = w.hwnd() else { return };
    unsafe { if let Ok(m) = GetModuleHandleW(None) { if let Ok(i) = LoadImageW(Some(m.into()), PCWSTR(32512 as *const u16), IMAGE_ICON, 48, 48, LR_SHARED) { SendMessageW(h, WM_SETICON, Some(WPARAM(ICON_BIG as usize)), Some(LPARAM(i.0 as isize))); } } }
}

/// Ouvre une page dans le navigateur de l'ordinateur (paiement, facture, lien d'un artiste). Seulement une adresse https, et sans passer par un interpréteur de commandes.
#[tauri::command]
fn open_web(url: String) -> Result<(), String> {
    if !url.starts_with("https://") || url.len() > 4000 || url.chars().any(|c| c.is_control() || c.is_whitespace() || c == '"') { return Err("adresse refusée".into()); }
    #[cfg(windows)] let r = std::process::Command::new("rundll32.exe").args(["url.dll,FileProtocolHandler", &url]).spawn();
    #[cfg(not(windows))] let r = std::process::Command::new("xdg-open").arg(&url).spawn();
    r.map(|_| ()).map_err(|e| e.to_string())
}

fn main() {
    if vst::a_part() || plugin::a_part() { return; }
    maj::attend();
    let mut ctx = tauri::generate_context!();
    // Essai automatique sur GitHub (tools/essai-windows.mjs) : ouvre le port de contrôle de WebView2, sur cette machine seulement.
    if let Some(port) = std::env::var("NEWLABS_ESSAI_PORT").ok().and_then(|p| p.parse::<u16>().ok()) {
        for w in &mut ctx.config_mut().app.windows { w.additional_browser_args = Some(format!("{} --remote-debugging-port={port}", w.additional_browser_args.as_deref().unwrap_or(""))); }
    }
    tauri::Builder::default()
        // en premier : une seconde NewLabs donne ses fichiers à celle qui tourne, puis se ferme
        .plugin(tauri_plugin_single_instance::init(|app, args, dossier| ouvre::encore(app, args, dossier)))
        .plugin(tauri_plugin_dialog::init())
        .register_asynchronous_uri_scheme_protocol("reseau", |_, q, rend| reseau::porte(q, rend))
        .manage(Saving::default()).manage(son::Son::default()).manage(vst::Vst::default()).manage(separe::Separe::default()).manage(maj::Maj::default()).manage(ouvre::Demandes::default())
        .setup(|app| { ouvre::depart(app.handle()); if let Some(w) = app.get_webview_window("main") { if !place::remet(&w) { tient(&w); } #[cfg(windows)] big_icon(&w); } Ok(()) })
        .on_window_event(|w, e| if let tauri::WindowEvent::CloseRequested { .. } = e { if let Some(w) = w.get_webview_window(w.label()) { place::note(&w); } })
        .invoke_handler(tauri::generate_handler![ouvre::ouvre_prend, save_file, save_open, save_chunk, save_close, sound_folders, add_sound_folders, remove_sound_folder, scan_sound_folder, read_sound, open_web, son::moteur_appareils, son::moteur_ouvre, son::moteur, son::moteur_micro, son::moteur_ferme, son::moteur_rendu, son::moteur_avance, vst::vst_liste, vst::vst_avance, vst::vst_dossier, vst::vst_charge, vst::vst_libere, vst::vst_reglages, vst::vst_regle, vst::vst_etat, vst::vst_changes, vst::vst_fenetre, plugin::plugin_etat, plugin::plugin_change, plugin::presets_lis, plugin::presets_ecris, separe::separe_dispo, separe::separe_modele, separe::separe_modele_pose, separe::separe_prend, separe::separe_son, separe::separe_lance, separe::separe_avance, separe::separe_lis, separe::separe_arrete, maj::maj_cherche, maj::maj_prend, maj::maj_avance, maj::maj_installe])
        .build(ctx)
        .expect("NewLabs n'a pas pu démarrer")
        .run(|app, ev| if let tauri::RunEvent::Exit = ev { vst::fin(app); });
}

// Pas de console en version finale sous Windows.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]
use tauri::{ipc::{InvokeBody, Request}, AppHandle};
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

fn main() {
    tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        .invoke_handler(tauri::generate_handler![save_file])
        .run(tauri::generate_context!())
        .expect("NewLabs n'a pas pu démarrer");
}

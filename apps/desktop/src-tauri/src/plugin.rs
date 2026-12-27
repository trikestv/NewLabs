//! Le plugin VST3 pour FL Studio et les autres logiciels : rangé dans l'application, copié là où ils le cherchent tous. Et le fichier de presets qu'il partage avec elle.
#[path = "../../../../packages/plugin/src/partage.rs"] mod partage;
use serde_json::{json, Value}; use std::{fs, path::{Path, PathBuf}};
/// Vide si l'application a été compilée sans lui : la page ne propose alors rien.
static PLUGIN: &[u8] = include_bytes!(concat!(env!("OUT_DIR"), "/NewLabs.vst3"));
const POSE: &str = "--plugin-installe"; const RETIRE: &str = "--plugin-retire";
fn dossier() -> Option<PathBuf> { if let Some(d) = std::env::var_os("NEWLABS_VST3") { return Some(d.into()); } if cfg!(windows) { std::env::var_os("CommonProgramFiles").map(|d| PathBuf::from(d).join("VST3")) } else { None } }
fn cible() -> Result<PathBuf, String> { Ok(dossier().ok_or("dossier des plugins introuvable")?.join("NewLabs.vst3")) }

/// Un logiciel ouvert tient l'ancien fichier : il est mis de côté sous un autre nom, et disparaît à l'installation suivante.
fn ecarte(f: &Path) -> std::io::Result<()> { if let Some(d) = f.parent() { for x in fs::read_dir(d)?.flatten() { if x.file_name().to_string_lossy().starts_with("NewLabs.vst3.ancien-") { let _ = fs::remove_file(x.path()); } } } if !f.exists() { return Ok(()); } if fs::remove_file(f).is_ok() { return Ok(()); } let mut n = 0; loop { let v = f.with_file_name(format!("NewLabs.vst3.ancien-{n}")); if !v.exists() { return fs::rename(f, v); } n += 1; } }
fn pose(f: &Path) -> std::io::Result<()> { if let Some(d) = f.parent() { fs::create_dir_all(d)?; } let n = f.with_file_name("NewLabs.vst3.neuf"); fs::write(&n, PLUGIN)?; ecarte(f).and_then(|_| fs::rename(&n, f)).inspect_err(|_| { let _ = fs::remove_file(&n); }) }
fn fait(quoi: &str) -> std::io::Result<()> { let f = cible().map_err(std::io::Error::other)?; if quoi == POSE { pose(&f) } else { ecarte(&f) } }
/// Appelé par `main` avant l'interface, quand l'application s'est relancée avec les droits d'administrateur.
pub fn a_part() -> bool { let a = std::env::args().nth(1).unwrap_or_default(); if a != POSE && a != RETIRE { return false; } std::process::exit(match fait(&a) { Ok(()) => 0, Err(e) => e.raw_os_error().unwrap_or(1) }) }

/// Relance l'application en administrateur, le temps de la copie : Windows demande l'accord de l'utilisateur.
#[cfg(windows)]
fn eleve(quoi: &str) -> Result<(), String> {
    use windows::{core::{w, HSTRING, PCWSTR}, Win32::{Foundation::{CloseHandle, ERROR_CANCELLED}, System::Threading::{GetExitCodeProcess, WaitForSingleObject}, UI::{Shell::{ShellExecuteExW, SEE_MASK_NOASYNC, SEE_MASK_NOCLOSEPROCESS, SHELLEXECUTEINFOW}, WindowsAndMessaging::SW_HIDE}}};
    let (moi, q) = (HSTRING::from(std::env::current_exe().map_err(|e| e.to_string())?.as_os_str()), HSTRING::from(quoi));
    unsafe { let mut i = SHELLEXECUTEINFOW { cbSize: std::mem::size_of::<SHELLEXECUTEINFOW>() as u32, fMask: SEE_MASK_NOCLOSEPROCESS | SEE_MASK_NOASYNC, lpVerb: w!("runas"), lpFile: PCWSTR(moi.as_ptr()), lpParameters: PCWSTR(q.as_ptr()), nShow: SW_HIDE.0, ..Default::default() };
        if let Err(e) = ShellExecuteExW(&mut i) { return Err(if e.code() == ERROR_CANCELLED.to_hresult() { "refus".into() } else { e.message() }); } if i.hProcess.is_invalid() { return Err("la copie n'a pas démarré".into()); }
        WaitForSingleObject(i.hProcess, 60_000); let mut c = 1; let _ = GetExitCodeProcess(i.hProcess, &mut c); let _ = CloseHandle(i.hProcess); if c == 0 { Ok(()) } else { Err(std::io::Error::from_raw_os_error(c as i32).to_string()) } }
}
#[cfg(not(windows))] fn eleve(_q: &str) -> Result<(), String> { Err("Windows seulement".into()) }

/// `la` : installé. `neuf` : c'est bien celui de cette version.
#[tauri::command]
pub async fn plugin_etat() -> Value { let f = cible().ok(); let la = f.as_ref().is_some_and(|f| f.exists()); let neuf = la && f.as_ref().is_some_and(|f| fs::metadata(f).is_ok_and(|m| m.len() == PLUGIN.len() as u64) && fs::read(f).is_ok_and(|b| b == PLUGIN)); json!({ "dispo": !PLUGIN.is_empty() && f.is_some(), "la": la, "neuf": neuf, "ou": f.map(|f| f.to_string_lossy().into_owned()) }) }
/// Installe, met à jour ou retire. « refus » : l'utilisateur a dit non à Windows.
#[tauri::command]
pub async fn plugin_change(retire: bool) -> Result<Value, String> { if PLUGIN.is_empty() { return Err("plugin absent de cette version".into()); } let q = if retire { RETIRE } else { POSE }; if let Err(e) = fait(q) { if e.kind() != std::io::ErrorKind::PermissionDenied { return Err(e.to_string()); } eleve(q)?; } Ok(plugin_etat().await) }

/// Presets partagés : date et contenu, ou rien si la page a déjà lu cette version-là.
#[tauri::command]
pub async fn presets_lis(vu: f64) -> Option<(f64, String)> { let d = partage::date(); if d > 0.0 && d == vu { None } else { Some((d, partage::lis())) } }
#[tauri::command]
pub async fn presets_ecris(x: String) -> Result<f64, String> { partage::ecris(&x)?; Ok(partage::date()) }

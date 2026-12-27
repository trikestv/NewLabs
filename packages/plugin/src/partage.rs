//! Presets partagés entre l'application et le plugin : un fichier dans le dossier de l'utilisateur, écrit d'un seul coup pour ne jamais être lu à moitié.
use std::{fs, path::PathBuf};
const TROP: u64 = 8 << 20;
pub fn dossier() -> Option<PathBuf> { let b = std::env::var_os("NEWLABS_PRESETS").map(PathBuf::from).or_else(|| std::env::var_os(if cfg!(windows) { "APPDATA" } else { "XDG_CONFIG_HOME" }).map(|d| PathBuf::from(d).join("NewLabs"))).or_else(|| std::env::var_os("HOME").map(|d| PathBuf::from(d).join(".config/NewLabs")))?; Some(b) }
/// Contenu du fichier, vide s'il n'existe pas ou s'il est illisible.
pub fn lis() -> String { let Some(f) = dossier().map(|d| d.join("presets.json")) else { return String::new() }; match fs::metadata(&f) { Ok(m) if m.len() <= TROP => fs::read_to_string(f).unwrap_or_default(), _ => String::new() } }
/// Date de la dernière écriture, pour ne relire qu'après un changement.
pub fn date() -> f64 { dossier().and_then(|d| fs::metadata(d.join("presets.json")).ok()).and_then(|m| m.modified().ok()).and_then(|t| t.duration_since(std::time::UNIX_EPOCH).ok()).map_or(0.0, |d| d.as_secs_f64()) }
pub fn ecris(x: &str) -> Result<(), String> { if x.len() as u64 > TROP { return Err("trop de presets".into()); } let d = dossier().ok_or("dossier introuvable")?; fs::create_dir_all(&d).map_err(|e| e.to_string())?; let t = d.join(format!("presets-{}.tmp", std::process::id())); fs::write(&t, x).map_err(|e| e.to_string())?; fs::rename(&t, d.join("presets.json")).map_err(|e| e.to_string()) }

//! Dossiers de sons choisis par l'utilisateur. L'interface ne peut lister et lire que des sons placés dans ces dossiers.
use std::{fs, io, path::{Path, PathBuf}};

const EXT: [&str; 14] = ["wav", "wave", "mp3", "flac", "ogg", "oga", "opus", "m4a", "aac", "aif", "aiff", "aifc", "mid", "midi"];
const MAX_FILES: usize = 30_000;
const MAX_DEPTH: usize = 16;
const MAX_BYTES: u64 = 600 << 20;

pub fn is_sound(p: &Path) -> bool { p.extension().and_then(|e| e.to_str()).is_some_and(|e| EXT.contains(&e.to_ascii_lowercase().as_str())) }

/// Tous les sons d'un dossier et de ses sous-dossiers : chemin relatif (avec des /) et taille. Les raccourcis et dossiers cachés sont ignorés.
pub fn scan(dir: &Path) -> Vec<(String, u64)> {
    let mut out = vec![]; let mut todo = vec![(dir.to_path_buf(), 0usize)];
    while let Some((d, depth)) = todo.pop() {
        let Ok(rd) = fs::read_dir(&d) else { continue };
        for e in rd.flatten() {
            let name = e.file_name(); if name.to_string_lossy().starts_with('.') || name == "__MACOSX" { continue; }
            let Ok(t) = e.file_type() else { continue }; let p = e.path();
            if t.is_dir() { if depth < MAX_DEPTH { todo.push((p, depth + 1)); } }
            else if t.is_file() && is_sound(&p) {
                let Ok(rel) = p.strip_prefix(dir) else { continue }; let rel: Vec<_> = rel.components().map(|c| c.as_os_str().to_string_lossy().into_owned()).collect();
                out.push((rel.join("/"), e.metadata().map(|m| m.len()).unwrap_or(0))); if out.len() >= MAX_FILES { out.sort(); return out; }
            }
        }
    }
    out.sort_by_key(|x| x.0.to_lowercase()); out
}

/// Chemin réel d'un son, seulement s'il est bien dans l'un des dossiers choisis.
pub fn resolve(dirs: &[PathBuf], dir: &str, rel: &str) -> Result<PathBuf, String> {
    let dir = dirs.iter().find(|d| d.as_path() == Path::new(dir)).ok_or("ce dossier n'est plus dans tes banques de sons")?;
    let root = dir.canonicalize().map_err(|_| "dossier introuvable")?; let p = dir.join(rel).canonicalize().map_err(|_| "fichier introuvable")?;
    if !p.starts_with(&root) || !is_sound(&p) { return Err("fichier refusé".into()); }
    if fs::metadata(&p).map_err(|e| e.to_string())?.len() > MAX_BYTES { return Err("fichier trop lourd".into()); } Ok(p)
}

/// La liste des dossiers tient dans un petit fichier texte, un chemin par ligne.
pub fn load(list: &Path) -> Vec<PathBuf> { fs::read_to_string(list).unwrap_or_default().lines().filter(|l| !l.is_empty()).map(PathBuf::from).collect() }
pub fn save(list: &Path, dirs: &[PathBuf]) -> io::Result<()> { if let Some(d) = list.parent() { fs::create_dir_all(d)?; } fs::write(list, dirs.iter().map(|d| d.to_string_lossy()).collect::<Vec<_>>().join("\n")) }
pub fn add(dirs: &mut Vec<PathBuf>, new: impl IntoIterator<Item = PathBuf>) { for d in new { if !dirs.contains(&d) { dirs.push(d); } } }

#[cfg(test)]
mod tests {
    use super::*;
    fn tmp(n: &str) -> PathBuf { let d = std::env::temp_dir().join(format!("newlabs-{n}-{}", std::process::id())); let _ = fs::remove_dir_all(&d); fs::create_dir_all(&d).unwrap(); d }
    #[test] fn liste_les_sons_et_rien_d_autre() {
        let d = tmp("liste"); fs::create_dir_all(d.join("Kicks/808")).unwrap(); fs::create_dir_all(d.join(".cache")).unwrap();
        for f in ["Kicks/808/Long.WAV", "Kicks/a.mp3", "z.flac", "notes.txt", "photo.png", ".cache/x.wav", "Mélodie été.ogg"] { fs::write(d.join(f), b"abc").unwrap(); }
        assert_eq!(scan(&d).iter().map(|x| x.0.as_str()).collect::<Vec<_>>(), ["Kicks/808/Long.WAV", "Kicks/a.mp3", "Mélodie été.ogg", "z.flac"]); assert!(scan(&d).iter().all(|x| x.1 == 3)); assert!(scan(&d.join("absent")).is_empty());
    }
    #[test] fn refuse_tout_ce_qui_sort_des_dossiers() {
        let d = tmp("sur"); let autre = tmp("autre"); fs::write(d.join("ok.wav"), b"1").unwrap(); fs::write(d.join("secret.txt"), b"1").unwrap(); fs::write(autre.join("x.wav"), b"1").unwrap(); let dirs = vec![d.clone()]; let s = d.to_str().unwrap();
        assert!(resolve(&dirs, s, "ok.wav").is_ok()); assert!(resolve(&dirs, s, "secret.txt").is_err()); assert!(resolve(&dirs, autre.to_str().unwrap(), "x.wav").is_err());
        let sortie = format!("../{}/x.wav", autre.file_name().unwrap().to_str().unwrap()); assert!(resolve(&dirs, s, &sortie).is_err()); assert!(resolve(&dirs, s, autre.join("x.wav").to_str().unwrap()).is_err()); assert!(resolve(&dirs, s, "absent.wav").is_err());
    }
    #[test] fn garde_la_liste_des_dossiers() {
        let d = tmp("cfg"); let f = d.join("sous/dossiers.txt"); assert!(load(&f).is_empty()); let mut l = vec![]; add(&mut l, [PathBuf::from("C:\\Sons"), PathBuf::from("D:\\Pack été")]); add(&mut l, [PathBuf::from("C:\\Sons")]); assert_eq!(l.len(), 2); save(&f, &l).unwrap(); assert_eq!(load(&f), l);
    }
}

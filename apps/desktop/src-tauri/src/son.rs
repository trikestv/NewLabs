//! Commandes du moteur audio natif. Le travail est dans `packages/natif` ; ici, seulement le lien avec la page.
use newlabs_natif::{moteur::{greffe, rend, Choix, Moteur}, proto}; use serde_json::{json, Value}; use std::sync::{atomic::{AtomicBool, AtomicU32, Ordering::Relaxed}, Mutex}; use crate::vst::Vst; use tauri::{ipc::{InvokeBody, Request, Response}, State};
#[derive(Default)] pub struct Son(Mutex<Option<Moteur>>, AtomicU32); impl Son { pub fn arrete(&self) { if let Ok(mut m) = self.0.lock() { *m = None; } } }
fn e<E: ToString>(x: E) -> String { x.to_string() }
/// Essais automatiques sur une machine sans carte son : une carte imaginaire prend sa place.
fn essai() -> bool { std::env::var("NEWLABS_ESSAI_SON").is_ok_and(|v| v == "1") }

#[tauri::command]
pub async fn moteur_appareils() -> Result<Value, String> {
    if essai() { let l = json!([{ "id": "essai", "nom": "Essai", "def": true }]); return Ok(json!({ "sorties": l, "entrees": l })); }
    #[cfg(windows)] { let (s, m) = newlabs_natif::son::appareils()?; let v = |l: Vec<(String, String, bool)>| l.into_iter().map(|(id, nom, def)| json!({ "id": id, "nom": nom, "def": def })).collect::<Vec<_>>(); Ok(json!({ "sorties": v(s), "entrees": v(m) })) }
    #[cfg(not(windows))] Ok(json!({ "sorties": [], "entrees": [] }))
}
/// Ouvre la sortie. Un moteur déjà ouvert est fermé d'abord : en mode exclusif, la carte ne se partage pas.
#[tauri::command]
pub async fn moteur_ouvre(st: State<'_, Son>, sortie: String, exclusif: bool, trames: u32) -> Result<Value, String> {
    let mut m = st.0.lock().map_err(e)?; *m = None; let n = Moteur::ouvre(Choix { sortie: if essai() { "essai".into() } else { sortie }, exclusif, trames, sr: 0 })?; let i = n.infos.clone(); *m = Some(n);
    Ok(json!({ "sr": i.sr, "trames": i.trames, "sortie": i.sortie_ms, "exclusif": i.exclusif, "nom": i.nom, "format": i.format }))
}
/// Reçoit un paquet d'ordres et rend ce que le moteur a produit depuis la dernière fois.
#[tauri::command]
pub async fn moteur(st: State<'_, Son>, vst: State<'_, Vst>, request: Request<'_>) -> Result<Response, String> {
    let InvokeBody::Raw(b) = request.body() else { return Err("données invalides".into()) }; let o = proto::lit(b)?; let g = st.0.lock().map_err(e)?; let m = g.as_ref().ok_or("Le moteur audio est fermé.")?; { let r = vst.r.lock().map_err(e)?; m.ordres_vst(o, &r); } Ok(Response::new(proto::ecrit(&m.retours())))
}
#[tauri::command]
pub async fn moteur_micro(st: State<'_, Son>, id: Option<String>) -> Result<Value, String> { let g = st.0.lock().map_err(e)?; let i = g.as_ref().ok_or("Le moteur audio est fermé.")?.micro(id.as_deref())?; Ok(json!({ "ms": i.ms, "nom": i.nom })) }
#[tauri::command]
pub async fn moteur_ferme(st: State<'_, Son>) -> Result<(), String> { *st.0.lock().map_err(e)? = None; Ok(()) }
/// Export avec des plugins : le site ne sait pas les jouer, le moteur natif s'en charge, sur son propre fil. En-têtes : fréquence, temps de départ, nombre d'échantillons. Rend la sonie, la vraie crête, puis les deux voies.
#[tauri::command]
pub async fn moteur_rendu(st: State<'_, Son>, vst: State<'_, Vst>, request: Request<'_>) -> Result<Response, String> {
    let InvokeBody::Raw(b) = request.body() else { return Err("données invalides".into()) }; let h = |k: &str| request.headers().get(k).and_then(|v| v.to_str().ok()).and_then(|v| v.parse::<f64>().ok()).ok_or("export mal décrit"); let (sr, de, n) = (h("x-sr")?, h("x-de")?, h("x-n")?); if !(8000.0..=192000.0).contains(&sr) || n < 1.0 { return Err("export mal décrit".into()); }
    let o = greffe(proto::lit(b)?, &*vst.r.lock().map_err(e)?); st.1.store(0, Relaxed); let av = &st.1; let x = std::thread::scope(|s| s.spawn(|| rend(o, sr as f32, de, n as usize, av, &AtomicBool::new(false))).join()).map_err(|_| "L’export s’est arrêté.".to_string())??;
    let mut v = Vec::with_capacity(16 + x.l.len() * 8); v.extend_from_slice(&x.lufs.to_le_bytes()); v.extend_from_slice(&x.tp.to_le_bytes()); for c in [&x.l, &x.r] { for s in c.iter() { v.extend_from_slice(&s.to_le_bytes()); } } Ok(Response::new(v))
}
/// Avancement de l'export, de 0 à 1.
#[tauri::command] pub fn moteur_avance(st: State<'_, Son>) -> f64 { st.1.load(Relaxed) as f64 / 1000.0 }

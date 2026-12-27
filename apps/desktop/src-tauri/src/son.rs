//! Commandes du moteur audio natif. Le travail est dans `packages/natif` ; ici, seulement le lien avec la page.
use newlabs_natif::{moteur::{Choix, Moteur}, proto}; use serde_json::{json, Value}; use std::sync::Mutex; use tauri::{ipc::{InvokeBody, Request, Response}, State};
#[derive(Default)] pub struct Son(Mutex<Option<Moteur>>);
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
pub async fn moteur(st: State<'_, Son>, request: Request<'_>) -> Result<Response, String> {
    let InvokeBody::Raw(b) = request.body() else { return Err("données invalides".into()) }; let o = proto::lit(b)?; let g = st.0.lock().map_err(e)?; let m = g.as_ref().ok_or("Le moteur audio est fermé.")?; m.ordres(o); Ok(Response::new(proto::ecrit(&m.retours())))
}
#[tauri::command]
pub async fn moteur_micro(st: State<'_, Son>, id: Option<String>) -> Result<Value, String> { let g = st.0.lock().map_err(e)?; let i = g.as_ref().ok_or("Le moteur audio est fermé.")?.micro(id.as_deref())?; Ok(json!({ "ms": i.ms, "nom": i.nom })) }
#[tauri::command]
pub async fn moteur_ferme(st: State<'_, Son>) -> Result<(), String> { *st.0.lock().map_err(e)? = None; Ok(()) }

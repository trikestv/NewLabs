//! Commandes de la séparation native. Le calcul est dans `packages/natif/src/separe.rs` ; la page envoie le modèle et le son, puis vient chercher les pistes au fur et à mesure.
use newlabs_dsp::separe::Scn; use newlabs_natif::separe::Travail; use serde_json::{json, Value}; use std::sync::{Arc, Mutex}; use tauri::{ipc::{InvokeBody, Request, Response}, State};
#[derive(Default)] pub struct Separe { nets: Mutex<[Option<Arc<Scn>>; 2]>, son: Mutex<[Vec<f32>; 2]>, t: Mutex<Option<Travail>> }
fn e<E: ToString>(x: E) -> String { x.to_string() }
fn brut<'a>(r: &'a Request<'_>) -> Result<&'a [u8], String> { match r.body() { InvokeBody::Raw(b) => Ok(b), _ => Err("données invalides".into()) } }
fn tete(r: &Request<'_>, k: &str) -> Option<usize> { r.headers().get(k)?.to_str().ok()?.parse().ok() }
#[tauri::command] pub fn separe_dispo() -> bool { true }
/// Vrai si ce modèle est déjà en mémoire. L'autre est oublié : le grand pèse 170 Mo une fois ouvert.
#[tauri::command] pub fn separe_modele(st: State<'_, Separe>, grand: bool) -> Result<bool, String> { let mut n = st.nets.lock().map_err(e)?; n[!grand as usize] = None; Ok(n[grand as usize].is_some()) }
#[tauri::command] pub async fn separe_modele_pose(st: State<'_, Separe>, request: Request<'_>) -> Result<(), String> { let g = tete(&request, "x-grand") == Some(1); let n = Scn::new(brut(&request)?).ok_or("modèle illisible")?; st.nets.lock().map_err(e)?[g as usize] = Some(Arc::new(n)); Ok(()) }
#[tauri::command] pub async fn separe_prend(st: State<'_, Separe>, n: usize) -> Result<(), String> { if n == 0 || n > 44100 * 60 * 20 { return Err("durée refusée".into()); } *st.t.lock().map_err(e)? = None; *st.son.lock().map_err(e)? = [vec![0.0; n], vec![0.0; n]]; Ok(()) }
#[tauri::command] pub async fn separe_son(st: State<'_, Separe>, request: Request<'_>) -> Result<(), String> { let (c, a) = (tete(&request, "x-voie").filter(|c| *c < 2).ok_or("son mal décrit")?, tete(&request, "x-debut").ok_or("son mal décrit")?); let b = brut(&request)?; let mut s = st.son.lock().map_err(e)?; let o = s[c].get_mut(a..a + b.len() / 4).ok_or("son mal décrit")?; for (o, b) in o.iter_mut().zip(b.chunks_exact(4)) { *o = f32::from_le_bytes([b[0], b[1], b[2], b[3]]); } Ok(()) }
/// Lance le calcul et rend le nombre de cœurs pris.
#[tauri::command] pub async fn separe_lance(st: State<'_, Separe>, grand: bool) -> Result<usize, String> { let net = st.nets.lock().map_err(e)?[grand as usize].clone().ok_or("modèle absent")?; let son = std::mem::take(&mut *st.son.lock().map_err(e)?); if son[0].is_empty() { return Err("aucun son".into()); } let t = Travail::lance(net, son, if grand { 800 } else { 400 }); let f = t.fils; *st.t.lock().map_err(e)? = Some(t); Ok(f) }
#[tauri::command] pub fn separe_avance(st: State<'_, Separe>) -> Result<Value, String> { let t = st.t.lock().map_err(e)?; let (p, pret, err) = t.as_ref().ok_or("aucune séparation en cours")?.avance(); Ok(json!({ "p": p, "pret": pret, "err": err })) }
#[tauri::command] pub async fn separe_lis(st: State<'_, Separe>, a: usize, z: usize) -> Result<Response, String> { Ok(Response::new(st.t.lock().map_err(e)?.as_ref().ok_or("aucune séparation en cours")?.lis(a, z))) }
#[tauri::command] pub fn separe_arrete(st: State<'_, Separe>) { if let Ok(mut t) = st.t.lock() { *t = None; } }

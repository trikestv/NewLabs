//! Le serveur de NewLabs peut être en « http:// ». WebView2 interdit à une page sûre de l'appeler : ce programme porte donc ses demandes, sans rien y lire ni y changer.
//! Ce qui est privé est déjà chiffré par la page (`apps/web/src/enveloppe.ts`). Rien d'autre que ce serveur ne peut être joint par ici, et seulement pour le canal, les fichiers signés et l'état du service.
use std::{io::Read, sync::OnceLock, time::Duration}; use tauri::{http::{Request, Response}, UriSchemeResponder};
const CONFIG: &str = include_str!("../../../../newlabs.config.json");
/// L'adresse, écrite dans l'exe à la compilation. Un essai automatique peut en donner une autre, sur sa propre machine seulement.
fn base() -> &'static str { static B: OnceLock<String> = OnceLock::new(); B.get_or_init(|| { if let Ok(e) = std::env::var("NEWLABS_ESSAI_SERVEUR") { if e.starts_with("http://127.0.0.1:") { return e; } } option_env!("NEWLABS_SERVER").filter(|s| !s.is_empty()).map(str::to_string).or_else(|| serde_json::from_str::<serde_json::Value>(CONFIG).ok()?.get("serveur")?.as_str().map(str::to_string)).unwrap_or_default().trim_end_matches('/').to_string() }) }
fn agent() -> &'static ureq::Agent { static A: OnceLock<ureq::Agent> = OnceLock::new(); A.get_or_init(|| ureq::Agent::config_builder().timeout_connect(Some(Duration::from_secs(6))).timeout_recv_response(Some(Duration::from_secs(90))).http_status_as_error(false).max_redirects(0).user_agent(concat!("NewLabs/", env!("CARGO_PKG_VERSION"))).build().new_agent()) }
/// Les seules routes que la page a le droit de demander.
fn permis(m: &str, p: &str) -> bool { let p = p.split('?').next().unwrap_or(""); match m { "POST" => p == "/api/v1/canal" || p.strip_prefix("/api/v1/canal/").is_some_and(|x| x.len() == 22 && x.bytes().all(|c| c.is_ascii_alphanumeric() || c == b'-' || c == b'_')), "GET" => p == "/api/v1/health" || p.strip_prefix("/api/v1/files/").is_some_and(|x| x.len() == 32 && x.bytes().all(|c| c.is_ascii_hexdigit())), _ => false } }
pub fn porte(q: Request<Vec<u8>>, rend: UriSchemeResponder) { std::thread::spawn(move || rend.respond(passe(&q))); }
fn passe(q: &Request<Vec<u8>>) -> Response<Vec<u8>> {
    let origine = q.headers().get("origin").and_then(|v| v.to_str().ok()).filter(|o| ["tauri://localhost", "http://tauri.localhost", "https://tauri.localhost"].contains(o)).unwrap_or("https://tauri.localhost").to_string();
    let rep = |s: u16| Response::builder().status(s).header("access-control-allow-origin", &origine).header("cross-origin-resource-policy", "cross-origin").header("vary", "origin");
    let vide = |s: u16| rep(s).body(vec![]).unwrap_or_default(); let (m, p) = (q.method().as_str(), q.uri().path_and_query().map_or("/", |p| p.as_str())); if m == "OPTIONS" { return rep(204).header("access-control-allow-methods", "GET, POST").header("access-control-allow-headers", "content-type, range").body(vec![]).unwrap_or_default(); }
    if !base().starts_with("http://") || !permis(m, p) { return vide(403); } let url = format!("{}{p}", base()); let tete = |k: &str| q.headers().get(k).and_then(|v| v.to_str().ok());
    let r = if m == "POST" { agent().post(&url).header("content-type", "text/plain").send(&q.body()[..]) } else { let mut g = agent().get(&url); if let Some(v) = tete("range") { g = g.header("range", v); } g.call() };
    let Ok(r) = r else { return vide(502) }; let mut o = rep(r.status().as_u16()).header("access-control-expose-headers", "content-range, content-length"); for k in ["content-type", "content-range", "accept-ranges", "cache-control"] { if let Some(v) = r.headers().get(k).and_then(|v| v.to_str().ok()) { o = o.header(k, v); } }
    let mut b = vec![]; if r.into_body().into_reader().take(300 << 20).read_to_end(&mut b).is_err() { return vide(502); } o.body(b).unwrap_or_default()
}
#[cfg(test)] mod tests { use super::*;
    #[test] fn seulement_ce_quil_faut() { let id = "a".repeat(22); let f = "0f".repeat(16); assert!(permis("POST", "/api/v1/canal")); assert!(permis("POST", &format!("/api/v1/canal/{id}"))); assert!(permis("GET", &format!("/api/v1/files/{f}?e=1&s=x"))); assert!(permis("GET", "/api/v1/health")); for (m, p) in [("POST", "/api/v1/auth/login"), ("GET", "/"), ("DELETE", "/api/v1/canal"), ("POST", "/api/v1/canal/../auth"), ("GET", "/api/v1/files/../../x")] { assert!(!permis(m, p), "{m} {p}"); } }
    #[test] fn adresse_lisible() { assert!(base().is_empty() || base().starts_with("http")); }
}

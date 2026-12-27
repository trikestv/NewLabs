//! Pour les essais : le moteur natif derrière un petit serveur local, à la place de l'application Windows. `cargo run --release --example pont 8799`
use newlabs_natif::{moteur::{Choix, Moteur}, proto}; use serde_json::{json, Value}; use std::{io::{Read, Write}, net::TcpListener};
fn main() {
    let port: u16 = std::env::args().nth(1).and_then(|p| p.parse().ok()).unwrap_or(8799); let l = TcpListener::bind(("127.0.0.1", port)).unwrap(); println!("prêt"); let mut m: Option<Moteur> = None; let mut coupe = false;
    for s in l.incoming() { let Ok(mut s) = s else { continue }; let mut b = vec![]; let mut t = [0u8; 65536]; let (tete, n) = loop { let k = s.read(&mut t).unwrap_or(0); if k == 0 { break (String::new(), 0); } b.extend_from_slice(&t[..k]); if let Some(i) = b.windows(4).position(|w| w == b"\r\n\r\n") { break (String::from_utf8_lossy(&b[..i]).into_owned(), i + 4); } };
        let cmd = tete.split_whitespace().nth(1).unwrap_or("/").trim_start_matches('/').to_string(); let taille: usize = tete.lines().find_map(|l| l.to_ascii_lowercase().strip_prefix("content-length:").and_then(|v| v.trim().parse().ok())).unwrap_or(0); while b.len() < n + taille { let k = s.read(&mut t).unwrap_or(0); if k == 0 { break; } b.extend_from_slice(&t[..k]); } let corps = &b[n.min(b.len())..];
        let a: Value = if cmd == "moteur" { Value::Null } else { serde_json::from_slice(corps).unwrap_or(Value::Null) }; let ok = |v: Value| Ok(serde_json::to_vec(&v).unwrap());
        let r: Result<Vec<u8>, String> = match cmd.as_str() {
            "moteur_appareils" => { let l = json!([{ "id": "essai", "nom": "Essai", "def": true }, { "id": "absente", "nom": "Carte débranchée", "def": false }]); ok(json!({ "sorties": l, "entrees": [l[0]] })) }
            "moteur_ouvre" => { m = None; coupe = false; if a["sortie"] == "absente" { Err("Cette sortie audio n’est plus là.".into()) } else { Moteur::ouvre(Choix { sortie: "essai".into(), exclusif: a["exclusif"].as_bool().unwrap_or(false), trames: a["trames"].as_u64().unwrap_or(256) as u32, sr: 0 }).map(|x| { let i = x.infos.clone(); m = Some(x); serde_json::to_vec(&json!({ "sr": i.sr, "trames": i.trames, "sortie": i.sortie_ms, "exclusif": i.exclusif, "nom": i.nom, "format": i.format })).unwrap() }) } }
            "moteur" => match &m { Some(x) if !coupe => proto::lit(corps).map(|o| { x.ordres(o); proto::ecrit(&x.retours()) }), _ => Err("La carte son a été débranchée ou changée.".into()) },
            "moteur_micro" => match &m { Some(x) => x.micro(a["id"].as_str()).map(|i| serde_json::to_vec(&json!({ "ms": i.ms, "nom": i.nom })).unwrap()), _ => Err("fermé".into()) },
            "moteur_ferme" => { m = None; ok(Value::Null) } "debranche" => { coupe = true; ok(Value::Null) } _ => ok(json!([])),
        };
        let (code, corps) = match r { Ok(v) => ("200 OK", v), Err(e) => ("500 Erreur", e.into_bytes()) }; let _ = write!(s, "HTTP/1.1 {code}\r\ncontent-length: {}\r\naccess-control-allow-origin: *\r\naccess-control-allow-headers: *\r\ncross-origin-resource-policy: cross-origin\r\nconnection: close\r\n\r\n", corps.len()); let _ = s.write_all(&corps); }
}

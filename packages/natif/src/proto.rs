//! Messages avec la page. Un paquet = longueur du texte (4 octets), texte JSON, bourrage jusqu'à un multiple de 8, puis les tableaux bruts à la suite. Dans le texte, un tableau est `{"f":[décalage, nombre]}` (32 bits flottants) ou `{"i":[…]}` (16 bits). Même format dans `natif.ts`.
use crate::coeur::{Ordre, Retour}; use newlabs_dsp::inst::{Bank, Sample}; use serde_json::{json, Value};

struct Lu<'a> { brut: &'a [u8] }
impl Lu<'_> {
    fn bout(&self, v: &Value, k: &str, t: usize) -> Result<&[u8], String> { let a = v.get(k).and_then(|x| x.as_array()).ok_or("tableau attendu")?; let n = |i: usize| a.get(i).and_then(|x| x.as_u64()).map(|x| x as usize).ok_or("tableau mal décrit"); let (o, n) = (n(0)?, n(1)?); let fin = n.checked_mul(t).and_then(|x| x.checked_add(o)).ok_or("tableau trop grand")?; self.brut.get(o..fin).ok_or_else(|| "tableau hors du paquet".into()) }
    fn f32s(&self, v: &Value) -> Result<Vec<f32>, String> { Ok(self.bout(v, "f", 4)?.chunks_exact(4).map(|c| f32::from_le_bytes([c[0], c[1], c[2], c[3]])).collect()) }
    fn i16s(&self, v: &Value) -> Result<Vec<i16>, String> { Ok(self.bout(v, "i", 2)?.chunks_exact(2).map(|c| i16::from_le_bytes([c[0], c[1]])).collect()) }
}
fn nb(v: &Value) -> f64 { v.as_f64().unwrap_or(match v { Value::Bool(true) => 1.0, _ => 0.0 }) }
fn nbs(v: &[Value]) -> Vec<f64> { v.iter().map(nb).collect() }
/// Un paquet de la page. Le contenu est contrôlé ici : le fil audio ne reçoit que des ordres bien formés.
pub fn lit(p: &[u8]) -> Result<Vec<Ordre>, String> {
    if p.is_empty() { return Ok(vec![]); } let n = u32::from_le_bytes(p.get(..4).ok_or("paquet trop court")?.try_into().unwrap()) as usize; let texte = p.get(4..4 + n).ok_or("paquet tronqué")?; let l = Lu { brut: p.get((4 + n).div_ceil(8) * 8..).unwrap_or(&[]) };
    let v: Value = serde_json::from_slice(texte).map_err(|e| e.to_string())?; let mut out = vec![]; for c in v.as_array().ok_or("liste attendue")? { un(c, &l, &mut out)?; } Ok(out)
}
fn un(c: &Value, l: &Lu, out: &mut Vec<Ordre>) -> Result<(), String> {
    let a = c.as_array().ok_or("ordre illisible")?; let op = a.first().and_then(|x| x.as_str()).ok_or("ordre sans nom")?; let g = |i: usize| a.get(i).map_or(0.0, nb); let id = |i: usize| { let v = g(i); if (0.0..1e6).contains(&v) { Ok(v as usize) } else { Err("numéro refusé".to_string()) } };
    out.push(match op {
        "@batch" => { for x in a.get(1).and_then(|x| x.as_array()).ok_or("lot vide")? { un(x, l, out)?; } return Ok(()); }
        "@buf" => { let b = nbs(a.get(1).and_then(|x| x.as_array()).ok_or("tampon attendu")?); let nom = a.get(2).and_then(|x| x.as_str()).ok_or("tampon sans ordre")?; let r = nbs(&a[3..]); taille(nom, &r, b.len())?; Ordre::Tampon(b, nom.into(), r) }
        "@smp" => { let ch = a.get(3).and_then(|x| x.as_array()).ok_or("son sans voie")?.iter().map(|x| l.f32s(x)).collect::<Result<Vec<_>, _>>()?; if ch.is_empty() || ch.len() > 8 || ch.iter().any(|c| c.len() != ch[0].len()) { return Err("son mal formé".into()); } Ordre::Son(id(1)?, Sample { ch, sr: g(2) as f32 }) }
        "@bank" if a.get(4).is_some_and(|x| x.is_number()) => { let n = g(4); if !(1.0..=4e8).contains(&n) { return Err("banque trop grande".into()); } Ordre::BanqueDebut(id(1)?, id(2)?.clamp(1, 8), g(3) as f32, n as usize) }
        "@bankd" => Ordre::BanqueBout(id(1)?, g(2).max(0.0) as usize, l.i16s(a.get(3).ok_or("bout vide")?)?),
        "@bank" => { let ch = id(2)?.clamp(1, 8); let d = l.i16s(a.get(4).ok_or("banque vide")?)?; Ordre::Banque(id(1)?, Bank { d, ch, sr: g(3) as f32 }) }
        "@vst" => Ordre::Vst(g(3) as u32, g(1) as i32, Some(id(2)?)), "@vsti" => Ordre::Vst(g(2) as u32, g(1) as i32, None),
        "@mono" => Ordre::Mono(g(1) > 0.0), "@rec" => Ordre::Prise(g(2) > 0.0), "@stoprec" => Ordre::FinPrise, "@veille" => Ordre::Veille(g(1) > 0.0), "@remet" => Ordre::Remet,
        "@ask" => { let q = a.get(2).and_then(|x| x.as_array()).ok_or("question vide")?; Ordre::Demande(g(1), q.first().and_then(|x| x.as_str()).ok_or("question sans nom")?.into(), nbs(&q[1..])) }
        x if x.starts_with('@') => return Err(format!("ordre inconnu : {x}")),
        x => Ordre::Appel(x.into(), nbs(&a[1..])),
    }); Ok(())
}
/// Ces ordres lisent `n` groupes dans le tampon : on vérifie qu'ils y sont.
fn taille(nom: &str, a: &[f64], n: usize) -> Result<(), String> { let (k, g) = match nom { "notes_set" => (1, 4), "zones_set" => (2, 12), "auto_add" => (3, 2), "sampler_set" => (2, 2), "ch_beats" => (0, 1), _ => return Err(format!("tampon refusé pour {nom}")) }; let v = a.get(k).copied().unwrap_or(0.0); if v < 0.0 || v as usize * g > n { return Err(format!("tampon trop court pour {nom}")); } Ok(()) }

pub fn ecrit(r: &[Retour]) -> Vec<u8> {
    let mut brut: Vec<u8> = vec![]; let mut f = |v: &[f32]| { let o = brut.len(); for x in v { brut.extend_from_slice(&x.to_le_bytes()); } json!({ "f": [o, v.len()] }) };
    let j: Vec<Value> = r.iter().map(|x| match x {
        Retour::Mesure { b, roll, cin, m, sp, load, mic } => json!({ "t": "m", "b": b, "roll": roll, "cin": cin, "m": f(m), "sp": f(sp), "load": load, "mic": mic }),
        Retour::Prise { b, wrap, l, r } => { let l = f(l); let r = r.as_ref().map(|r| f(r)); json!({ "t": "rec", "b": b, "wrap": wrap, "l": l, "r": r }) }
        Retour::FinPrise => json!({ "t": "recend" }), Retour::Reponse(id, v) => json!({ "t": "ans", "id": id, "v": v }), Retour::Perdu(m) => json!({ "t": "perdu", "m": m }), Retour::MicroPerdu(m) => json!({ "t": "microperdu", "m": m }), Retour::Change(micro) => json!({ "t": "change", "micro": micro }), Retour::Muet => json!({ "t": "muet" }), Retour::Craque => json!({ "t": "craque" }),
    }).collect(); let t = serde_json::to_vec(&j).unwrap_or_else(|_| b"[]".to_vec()); let mut o = Vec::with_capacity(t.len() + brut.len() + 16); o.extend_from_slice(&(t.len() as u32).to_le_bytes()); o.extend_from_slice(&t); while o.len() % 8 != 0 { o.push(0); } o.extend_from_slice(&brut); o
}

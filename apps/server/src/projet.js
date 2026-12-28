// Projet partagé : modifications nommées par piste et par clip. La dernière reçue gagne ; deux personnes sur deux clips différents ne se gênent jamais.
const FIELDS = ['name', 'bpm', 'sig', 'key', 'loop', 'markers', 'lyrics', 'punch'], T = ['name', 'kind', 'color', 'vol', 'pan', 'mute', 'ab', 'fx', 'pre', 'sends', 'autos', 'synth', 'drums', 'sampler', 'frozen', 'arp', 'mon', 'vsti'];
const obj = x => x && typeof x === 'object' && !Array.isArray(x), id = x => typeof x === 'string' && x.length > 0 && x.length < 60, tid = x => Number.isSafeInteger(x) && x >= 0, safe = k => k !== '__proto__' && k !== 'constructor' && k !== 'prototype';
export function checkDoc(d) { if (!obj(d) || !Array.isArray(d.tracks) || !obj(d.master) || !obj(d.samples)) throw Object.assign(new Error('Projet illisible.'), { code: 400 }); if (d.tracks.length > 500 || !d.tracks.every(t => obj(t) && tid(t.id) && Array.isArray(t.clips))) throw Object.assign(new Error('Projet illisible.'), { code: 400 }); return d; }
/** Applique les modifications valides sur `d` et renvoie celles qui ont compté. */
export function applyOps(d, L) {
  const ok = [], tr = i => (i === 0 ? d.master : d.tracks.find(t => t.id === i));
  for (const o of L) { if (!obj(o)) continue; const t = o.tid !== undefined ? tr(o.tid) : null;
    if (o.o === 'p' && FIELDS.includes(o.k)) { if (o.v === undefined || o.v === null) delete d[o.k]; else d[o.k] = o.v; }
    else if (o.o === 't' && t && T.includes(o.k)) { if (o.v === undefined || o.v === null) delete t[o.k]; else t[o.k] = o.v; }
    else if (o.o === 't+' && obj(o.v) && tid(o.v.id) && o.v.id > 0 && Array.isArray(o.v.clips) && d.tracks.length < 500) { const i = d.tracks.findIndex(x => x.id === o.v.id); const v = { arm: false, solo: false, ...o.v }; if (i >= 0) d.tracks[i] = v; else d.tracks.push(v); }
    else if (o.o === 't-' && tid(o.tid) && o.tid > 0) { const n = d.tracks.length; d.tracks = d.tracks.filter(x => x.id !== o.tid); if (d.tracks.length === n) continue; }
    else if (o.o === 'ord' && Array.isArray(o.v)) { const at = new Map(o.v.map((x, i) => [x, i])); d.tracks.sort((a, b) => (at.get(a.id) ?? 1e6) - (at.get(b.id) ?? 1e6)); }
    else if (o.o === 'c' && t && obj(o.v) && id(o.v.id) && t.clips.length < 5000) { const i = t.clips.findIndex(x => x.id === o.v.id); if (i >= 0) t.clips[i] = o.v; else t.clips.push(o.v); }
    else if (o.o === 'c-' && t && id(o.id)) { const n = t.clips.length; t.clips = t.clips.filter(x => x.id !== o.id); if (t.clips.length === n) continue; }
    else if (o.o === 's' && id(o.id) && safe(o.id) && obj(o.v)) d.samples[o.id] = o.v;
    else continue; ok.push(o); }
  return ok;
}
/** Écart entre deux états d'un projet, sous forme de modifications. Les objets inchangés gardent la même référence : la comparaison est immédiate. */
export function diffOps(a, b) {
  const L = [], clean = t => { const { arm, solo, ...x } = t; return x; }; for (const k of FIELDS) if (a[k] !== b[k]) L.push({ o: 'p', k, v: b[k] ?? null }); for (const k in b.samples) if (a.samples[k] !== b.samples[k]) L.push({ o: 's', id: k, v: b.samples[k] });
  const A = new Map(a.tracks.map(t => [t.id, t])), B = new Set(b.tracks.map(t => t.id)); for (const t of a.tracks) if (!B.has(t.id)) L.push({ o: 't-', tid: t.id });
  for (const t of [...b.tracks, b.master]) { const o = t.id === 0 ? a.master : A.get(t.id); if (o === t) continue; if (!o) { L.push({ o: 't+', v: clean(t) }); continue; } for (const k of T) if (o[k] !== t[k]) L.push({ o: 't', tid: t.id, k, v: t[k] ?? null }); if (o.clips !== t.clips) { const C = new Map(o.clips.map(c => [c.id, c])), D = new Set(t.clips.map(c => c.id)); for (const c of t.clips) if (C.get(c.id) !== c) L.push({ o: 'c', tid: t.id, v: c }); for (const c of o.clips) if (!D.has(c.id)) L.push({ o: 'c-', tid: t.id, id: c.id }); } }
  const ia = a.tracks.map(t => t.id).filter(i => B.has(i)), all = [...ia, ...b.tracks.map(t => t.id).filter(i => !A.has(i))], ib = b.tracks.map(t => t.id); if (all.some((x, i) => x !== ib[i])) L.push({ o: 'ord', v: ib }); return L;
}
/** Sons cités par une modification. */
export const soundsOf = o => { const s = new Set(), clip = c => { if (c.sample) s.add(c.sample); if (c.src?.sample) s.add(c.src.sample); c.takes?.forEach(k => s.add(k.sample)); }, track = t => { t.clips?.forEach(clip); if (t.sampler?.sample) s.add(t.sampler.sample); t.drums?.own?.forEach(x => x && s.add(x.id)); if (t.frozen?.sample) s.add(t.frozen.sample); }; if (o.o === 'c') clip(o.v); if (o.o === 't+') track(o.v); if (o.o === 't' && o.v) track({ [o.k]: o.v }); return s; };
const plus = (L, f) => { const k = L.find(x => x.q === f.q && x.tid === f.tid && (x.nom ?? '') === (f.nom ?? '')); if (!k) { L.push(f); return; } k.n = (k.n ?? 1) + (f.n ?? 1); if (f.cl) k.cl = [...new Set([...(k.cl ?? []), ...f.cl])].slice(0, 60); if (f.v !== undefined) k.v = f.v; };
/** Réunit deux récits : « a déplacé 3 clips » plutôt que trois lignes. */
export const reunis = (a, b) => { const L = a.map(x => ({ ...x })); for (const f of b) plus(L, f); return L.slice(0, 16); };
const mot = x => String(x ?? '').slice(0, 60);
/** Ce que des modifications changent, dit simplement : quoi, sur quelle piste, quels clips. `d` est le projet AVANT de les appliquer. */
export function raconte(d, L0) {
  const L = Array.isArray(L0) ? L0.filter(obj) : [], F = [], tr = i => (i === 0 ? d.master : d.tracks.find(t => t.id === i)), nom = new Map(L.filter(o => o.o === 't+').map(o => [o.v?.id, o.v?.name])), dit = (q, tid, x = {}) => plus(F, { q, ...(tid !== undefined && { tid, piste: mot(tid === 0 ? '' : tr(tid)?.name ?? nom.get(tid)) }), ...x }), ote = new Set(L.filter(o => o.o === 'c-').map(o => o.id)), mis = new Set(L.filter(o => o.o === 'c').map(o => o.v?.id)), fin = c => c.start + (c.kind === 'midi' ? c.len : (c.dur * d.bpm) / 60);
  for (const o of L) { const t = o.tid !== undefined ? tr(o.tid) : null;
    if (o.o === 'p') { const q = { name: 'titre', bpm: 'tempo', sig: 'mesure', key: 'tonalite', markers: 'reperes', lyrics: 'paroles' }[o.k]; if (q) dit(q, undefined, { v: typeof o.v === 'object' ? undefined : mot(o.v) }); }
    else if (o.o === 't+') dit('piste+', o.v?.id); else if (o.o === 't-') dit('piste-', o.tid); else if (o.o === 'ord') { if (!L.some(x => x.o === 't+' || x.o === 't-')) dit('ordre'); }
    else if (o.o === 't' && t) { const x = t[o.k], v = o.v;
      if (o.k === 'fx') { const A = new Map((x ?? []).map(f => [f.uid, f])), B = new Map((Array.isArray(v) ? v : []).filter(obj).map(f => [f.uid, f])); let vu = false; for (const [k, f] of B) if (!A.has(k)) { dit('fx+', o.tid, { nom: mot(f.id), fx: mot(k) }); vu = true; } for (const [k, f] of A) if (!B.has(k)) { dit('fx-', o.tid, { nom: mot(f.id) }); vu = true; } if (!vu) for (const [k, f] of B) if (JSON.stringify(A.get(k)) !== JSON.stringify(f)) { dit('fx', o.tid, { nom: mot(f.id), fx: mot(k) }); vu = true; } if (!vu) dit('ordrefx', o.tid); }
      else if (o.k === 'name') dit('nom', o.tid, { v: mot(v) }); else if (o.k === 'mute') dit(v ? 'muet' : 'son', o.tid); else { const q = { vol: 'volume', pan: 'pan', color: 'couleur', autos: 'automation', synth: 'instrument', drums: 'instrument', sampler: 'instrument', arp: 'instrument', vsti: 'instrument', sends: 'envois', frozen: 'gel' }[o.k]; if (q) dit(q, o.tid); } }
    else if (o.o === 'c' && t && o.v) { const c = o.v, a = t.clips.find(x => x.id === c.id), cl = [mot(c.id)]; if (!a) { if (d.tracks.some(x => x.clips.some(y => y.id === c.id && ote.has(y.id)))) { dit('deplace', o.tid, { cl }); continue; } const g = t.clips.find(x => mis.has(x.id) && Math.abs(fin(x) - fin(c)) < 1e-3 && x.start < c.start); dit(g ? 'coupe' : 'clip+', o.tid, { cl: g ? [mot(g.id), ...cl] : cl, nom: g ? undefined : mot(c.name) }); continue; } if (L.some(x => x.o === 'c' && x.tid === o.tid && x.v && !t.clips.some(y => y.id === x.v.id) && Math.abs(fin(x.v) - fin(a)) < 1e-3 && x.v.start > a.start)) continue; /* la moitié gauche d'une coupe, déjà dite */ dit(JSON.stringify(a.notes) !== JSON.stringify(c.notes) ? 'notes' : a.start !== c.start && a.dur === c.dur && a.len === c.len ? 'deplace' : a.dur !== c.dur || a.len !== c.len || a.off !== c.off ? 'taille' : a.fin !== c.fin || a.fout !== c.fout || a.cin !== c.cin || a.cout !== c.cout ? 'fondu' : a.mute !== c.mute ? (c.mute ? 'clipmuet' : 'clipson') : 'clip', o.tid, { cl }); }
    else if (o.o === 'c-' && t && !mis.has(o.id)) dit('clip-', o.tid); }
  return F.slice(0, 16);
}

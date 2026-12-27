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

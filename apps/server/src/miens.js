// Mes projets, les mêmes sur tous mes appareils. Le serveur garde la dernière version de chaque projet et ses sons ; il ne réunit rien lui-même :
// un appareil qui n'a pas vu la dernière version est refusé (`ok: false`), il la relit et décide sans rien perdre (apps/web/src/synchro.ts).
import zlib from 'node:zlib'; import { checkDoc, soundsOf } from './projet.js';
const JOUR = 864e5, H = 3600e3, SID = /^[\w-]{1,60}$/, MAX = 2000;
/** Les sons dont un projet a besoin. */
export const sonsDe = d => { const s = new Set(); for (const t of [...d.tracks, d.master]) for (const x of soundsOf({ o: 't+', v: t })) if (SID.test(x)) s.add(x); return [...s]; };
export function makeMiens({ db, on, A, abo, push, tools }) {
  const { one, all, run, tx } = db, { bad, lost, limit, own, url, del, str, int, pris } = tools, now = () => Date.now();
  const cle = v => { if (typeof v !== 'string' || !SID.test(v) || v.startsWith('duo-')) bad('Projet illisible.'); return v; }, un = (u, id) => one('select * from miens where user=? and id=?', u.id, cle(id)), freine = u => limit('sy:' + u.id, 4000, H), quota = u => (abo.droits(u).espace || 1e6) * 1e6;
  const liste = v => { if (!Array.isArray(v) || v.length > 5000 || !v.every(x => typeof x === 'string' && SID.test(x))) bad('Sons illisibles.'); return [...new Set(v)]; }, manque = (u, L) => L.filter(s => !one('select 1 x from mien_sons where user=? and sid=?', u.id, s));
  const dit = (u, id, rev) => push(u.id, { t: 'projets', id, rev });
  on('GET', '/me/projets', ({ u }) => { freine(u); return { L: all('select id,name,rev,maj,jete,fin from miens where user=?', u.id).map(x => ({ id: x.id, name: x.name, rev: x.rev, maj: x.maj, jete: x.jete, ...(x.fin && { fin: true }) })), pris: pris(u.id), quota: quota(u) }; }, A);
  on('GET', '/me/projets/:id', ({ u, p }) => { freine(u); const x = un(u, p[0]); if (!x || x.fin) lost('Ce projet n’est plus en ligne.'); return { id: x.id, rev: x.rev, jete: x.jete, doc: JSON.parse(zlib.gunzipSync(x.doc).toString('utf8')) }; }, A);
  on('PUT', '/me/projets/:id', ({ u, p, b }) => {
    freine(u); const id = cle(p[0]), d = checkDoc(b.doc); if (d.id !== id) bad('Projet illisible.'); const s = JSON.stringify(d); if (s.length > 12e6) bad('Ce projet est trop gros.'); const doc = zlib.gzipSync(s, { level: 6 }), sons = sonsDe(d), t = now(), jete = typeof b.jete === 'number' && b.jete > 0 ? Math.min(b.jete, t) : null, maj = typeof d.updated === 'number' && isFinite(d.updated) ? d.updated : t;
    const r = tx(() => { const x = un(u, id); if ((x?.rev ?? 0) !== int(b.rev)) return { ok: false, rev: x?.rev ?? 0 }; if (!x && one('select count(*) n from miens where user=? and fin=0', u.id).n >= MAX) bad(`${MAX} projets au plus dans un compte.`); if (doc.length > (x?.octets ?? 0) && pris(u.id) + doc.length - (x?.octets ?? 0) > quota(u)) abo.exige(u, 'espace', 'Ton espace en ligne est plein.');
      const rev = (x?.rev ?? 0) + 1; run('insert into miens(user,id,name,doc,sons,octets,rev,maj,jete,fin,t) values(?,?,?,?,?,?,?,?,?,0,?) on conflict(user,id) do update set name=excluded.name, doc=excluded.doc, sons=excluded.sons, octets=excluded.octets, rev=excluded.rev, maj=excluded.maj, jete=excluded.jete, fin=0, t=excluded.t', u.id, id, str(typeof d.name === 'string' ? d.name.slice(0, 80) : '', 80) || 'Projet', doc, JSON.stringify(sons), doc.length, rev, maj, jete, t); return { ok: true, rev }; });
    if (r.ok) { r.manque = manque(u, sons); dit(u, id, r.rev); } return r;
  }, { ...A, big: true });
  /** Effacé pour de bon : il reste une ligne vide, pour que les autres appareils l'effacent aussi au lieu de le renvoyer. */
  on('DELETE', '/me/projets/:id', ({ u, p, q }) => { freine(u); const r = tx(() => { const x = un(u, p[0]); if (!x || x.fin) return { ok: true, rev: x?.rev ?? 0 }; if (x.rev !== int(q.get('rev') ?? 0)) return { ok: false, rev: x.rev }; run("update miens set doc='', sons='[]', octets=0, name='', rev=rev+1, fin=1, jete=?, t=? where user=? and id=?", now(), now(), u.id, x.id); return { ok: true, rev: x.rev + 1 }; }); if (r.ok) { balaie(u.id, 0); dit(u, p[0], r.rev); } return r; }, A);
  on('POST', '/me/sons/manque', ({ u, b }) => { freine(u); return { L: manque(u, liste(b.ids)) }; }, A);
  on('POST', '/me/sons/liens', ({ u, b }) => { freine(u); const o = {}; for (const s of liste(b.ids)) { const x = one('select file from mien_sons where user=? and sid=?', u.id, s); if (x) o[s] = url(x.file); } return o; }, A);
  on('PUT', '/me/sons/:sid', ({ u, p, b }) => { freine(u); if (!SID.test(p[0])) bad('Son illisible.'); const f = own(b.file, u, ['audio']), d = one('select file from mien_sons where user=? and sid=?', u.id, p[0]); if (d) { if (d.file !== f) del(f); return { ok: true }; } run('insert into mien_sons(user,sid,file,t) values(?,?,?,?)', u.id, p[0], f, now()); return { ok: true }; }, A);
  /** Les sons dont plus aucun projet ne se sert, après un jour : le temps qu'un envoi en cours se termine. */
  function balaie(user = 0, age = JOUR) { for (const s of all('select s.user, s.sid, s.file from mien_sons s where (?=0 or s.user=?) and s.t<=? and not exists (select 1 from miens m, json_each(m.sons) j where m.user=s.user and j.value=s.sid)', user, user, now() - age)) { run('delete from mien_sons where user=? and sid=?', s.user, s.sid); del(s.file); } }
  return { balaie, export: u => ({ projets: all('select id,name,rev,maj,jete,fin,doc from miens where user=?', u.id).map(({ doc, ...x }) => ({ ...x, projet: x.fin ? null : JSON.parse(zlib.gunzipSync(doc).toString('utf8')) })), sons: all('select sid,file,t from mien_sons where user=?', u.id) }) };
}

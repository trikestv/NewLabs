// Base SQLite : un fichier, aucune installation. Chaque migration est jouée une seule fois, dans l'ordre.
import { DatabaseSync } from 'node:sqlite'; import fs from 'node:fs'; import path from 'node:path';
const M = [`
create table users(id integer primary key, handle text not null unique collate nocase, name text not null, bio text not null default '', links text not null default '[]', avatar text, cover text, salt blob not null, pass blob not null, created integer not null, role text not null default 'membre', banned integer not null default 0, prefs text not null default '{}');
create table sessions(hash text primary key, user integer not null references users(id) on delete cascade, created integer not null, seen integer not null, ua text not null default '');
create table codes(user integer not null references users(id) on delete cascade, hash text not null);
create table files(id text primary key, user integer references users(id) on delete cascade, mime text not null, size integer not null, created integer not null, kind text not null, open integer not null default 0);
create table groups(id integer primary key, slug text not null unique, name text not null, about text not null default '', owner integer not null references users(id) on delete cascade, created integer not null, color text not null default '#8B5CF6');
create table group_members(grp integer not null references groups(id) on delete cascade, user integer not null references users(id) on delete cascade, role text not null default 'membre', t integer not null, primary key(grp, user));
create table challenges(id integer primary key, title text not null, about text not null default '', rules text not null default '', kind text not null default 'defi', starts integer not null, ends integer not null, by integer not null references users(id) on delete cascade, file text references files(id) on delete set null, grp integer references groups(id) on delete cascade);
create table posts(id integer primary key, user integer not null references users(id) on delete cascade, kind text not null, title text not null, body text not null default '', audio text references files(id), video text references files(id), cover text references files(id), file text references files(id), genre text not null default '', bpm real not null default 0, key integer not null default -1, dur real not null default 0, wave text not null default '', tags text not null default '', vis text not null default 'public', licence text not null default 'tous-droits', credits text not null default '', dl integer not null default 0, created integer not null, plays integer not null default 0, grp integer references groups(id) on delete set null, challenge integer references challenges(id) on delete set null, remix integer references posts(id) on delete set null, hidden integer not null default 0);
create index posts_user on posts(user, created); create index posts_new on posts(created);
create table likes(post integer not null references posts(id) on delete cascade, user integer not null references users(id) on delete cascade, t integer not null, primary key(post, user));
create table saves(post integer not null references posts(id) on delete cascade, user integer not null references users(id) on delete cascade, t integer not null, primary key(post, user));
create table comments(id integer primary key, post integer not null references posts(id) on delete cascade, user integer not null references users(id) on delete cascade, body text not null, at real, parent integer references comments(id) on delete cascade, created integer not null);
create table plays(post integer not null references posts(id) on delete cascade, day integer not null, who text not null, primary key(post, day, who));
create table follows(a integer not null references users(id) on delete cascade, b integer not null references users(id) on delete cascade, t integer not null, primary key(a, b));
create table blocks(a integer not null references users(id) on delete cascade, b integer not null references users(id) on delete cascade, primary key(a, b));
create table playlists(id integer primary key, user integer not null references users(id) on delete cascade, title text not null, open integer not null default 1, created integer not null);
create table playlist_items(pl integer not null references playlists(id) on delete cascade, post integer not null references posts(id) on delete cascade, pos real not null, primary key(pl, post));
create table convos(id integer primary key, title text not null default '', created integer not null, last integer not null);
create table convo_members(convo integer not null references convos(id) on delete cascade, user integer not null references users(id) on delete cascade, read integer not null default 0, primary key(convo, user));
create table messages(id integer primary key, convo integer not null references convos(id) on delete cascade, user integer not null references users(id) on delete cascade, body text not null, post integer references posts(id) on delete set null, project text, created integer not null);
create table notifs(id integer primary key, user integer not null references users(id) on delete cascade, kind text not null, by integer references users(id) on delete cascade, post integer references posts(id) on delete cascade, ref text not null default '', created integer not null, read integer not null default 0);
create table votes(challenge integer not null references challenges(id) on delete cascade, post integer not null references posts(id) on delete cascade, user integer not null references users(id) on delete cascade, primary key(challenge, user));
create table projects(id text primary key, owner integer not null references users(id) on delete cascade, name text not null, doc text not null, rev integer not null default 0, created integer not null, updated integer not null);
create table project_members(project text not null references projects(id) on delete cascade, user integer not null references users(id) on delete cascade, role text not null, t integer not null, primary key(project, user));
create table project_samples(project text not null references projects(id) on delete cascade, sid text not null, file text not null references files(id), primary key(project, sid));
create table backups(project text not null references projects(id) on delete cascade, t integer not null, by integer, doc text not null);
create table offers(id integer primary key, user integer not null references users(id) on delete cascade, kind text not null, title text not null, about text not null default '', terms text not null default 'gratuit', licence text not null default 'cc0', file text references files(id), demo text references files(id), cover text references files(id), tags text not null default '', created integer not null, gets integer not null default 0, hidden integer not null default 0);
create table offer_gets(offer integer not null references offers(id) on delete cascade, user integer not null references users(id) on delete cascade, licence text not null, t integer not null, primary key(offer, user));
create table reviews(offer integer not null references offers(id) on delete cascade, user integer not null references users(id) on delete cascade, stars integer not null, body text not null default '', t integer not null, primary key(offer, user));
create table reports(id integer primary key, user integer not null references users(id) on delete cascade, kind text not null, target text not null, reason text not null, created integer not null, state text not null default 'ouvert', by integer, note text not null default '');
create table journal(id integer primary key, by integer, what text not null, target text not null, note text not null default '', t integer not null);
`, `
alter table users add column perms text not null default '[]';
alter table users add column pin integer references posts(id) on delete set null;
update users set perms='["signalements","publications","comptes","defis"]' where role='moderateur';
create table reglages(k text primary key, v text not null);
create table erreurs(id integer primary key, t integer not null, route text not null, msg text not null);
create table formules(id text primary key, nom text not null, en text not null, descr text not null default '', descr_en text not null default '', prix integer not null default 0, devise text not null default 'eur', periode text not null default '', rang integer not null default 0, actif integer not null default 1, droits text not null default '{}', stripe text, stripe_clef text);
create table tarifs(stripe text primary key, formule text not null);
create table promos(id integer primary key, code text not null unique collate nocase, nom text not null, type text not null, valeur integer not null, duree integer not null default 1, formule text references formules(id) on delete set null, debut integer, fin integer, max integer not null default 0, par integer not null default 1, cond text not null default 'tous', liste text not null default '[]', actif integer not null default 1, note text not null default '', stripe text, stripe_clef text, created integer not null);
create table promo_prises(id integer primary key, promo integer not null references promos(id) on delete cascade, user integer references users(id) on delete set null, t integer not null, etat text not null, session text);
create index prises on promo_prises(promo, user);
create table abos(id integer primary key, user integer references users(id) on delete set null, formule text not null, etat text not null, source text not null, debut integer not null, fin integer, auto integer not null default 0, coupe integer not null default 0, client text, stripe text unique, prix integer not null default 0, devise text not null default 'eur', promo integer, retracte integer, rappel integer not null default 0, note text not null default '', created integer not null, updated integer not null);
create index abos_user on abos(user, etat);
create table paiements(id integer primary key, user integer references users(id) on delete set null, abo integer, formule text not null, montant integer not null, devise text not null, etat text not null, rembourse integer not null default 0, stripe text unique, intention text, facture text, created integer not null);
create index paiements_user on paiements(user); create index paiements_intention on paiements(intention);
create table evenements(id text primary key, type text not null, t integer not null);
`, `
create table commandes(id integer primary key, ref text not null unique, user integer references users(id) on delete set null, formule text not null, montant integer not null, devise text not null default 'eur', promo integer, prise integer, etat text not null, annonce integer, created integer not null, expire integer not null, paye integer, abo integer, avant text);
create index commandes_user on commandes(user, etat); create index commandes_etat on commandes(etat, expire);
create table abos2(id integer primary key, user integer references users(id) on delete set null, formule text not null, etat text not null, source text not null, debut integer not null, fin integer, coupe integer not null default 0, prix integer not null default 0, devise text not null default 'eur', promo integer, rappel integer not null default 0, note text not null default '', created integer not null, updated integer not null);
insert into abos2 select id,user,formule,case when etat='essai' then 'essai' when etat in ('actif','impaye','annule') then 'actif' else 'fini' end,case when source='stripe' then 'achat' else source end,debut,fin,coupe,prix,devise,promo,0,note,created,updated from abos;
drop table abos; alter table abos2 rename to abos; create index abos_user on abos(user, etat);
create table paiements2(id integer primary key, user integer references users(id) on delete set null, abo integer, formule text not null, montant integer not null, devise text not null, etat text not null, rembourse integer not null default 0, ref text, commande integer, created integer not null);
insert into paiements2 select id,user,abo,formule,montant,devise,etat,rembourse,null,null,created from paiements where etat<>'echec';
drop table paiements; alter table paiements2 rename to paiements; create index paiements_user on paiements(user);
drop table evenements; drop table tarifs; delete from promo_prises where etat<>'fait';
alter table promo_prises drop column session; alter table formules drop column stripe; alter table formules drop column stripe_clef; alter table promos drop column stripe; alter table promos drop column stripe_clef;
`, `
create table presets(user integer primary key references users(id) on delete cascade, rev integer not null, x text not null, t integer not null);
`, `
create table identites(par text not null, sub text not null, user integer not null references users(id) on delete cascade, nom text not null default '', t integer not null, primary key(par, sub));
create index identites_user on identites(user);
alter table sessions add column frais integer not null default 0;
create table invitations(id integer primary key, project text not null references projects(id) on delete cascade, user integer not null references users(id) on delete cascade, by integer not null references users(id) on delete cascade, role text not null, t integer not null, unique(project, user));
create index invitations_user on invitations(user);
create table activite(id integer primary key, project text not null references projects(id) on delete cascade, user integer references users(id) on delete set null, x text not null, t integer not null);
create index activite_projet on activite(project, id);
alter table project_members add column vu integer not null default 0;
alter table posts add column apercu text not null default '';
`, `
create table miens(user integer not null references users(id) on delete cascade, id text not null, name text not null, doc blob not null, sons text not null default '[]', octets integer not null default 0, rev integer not null, maj integer not null, jete integer, fin integer not null default 0, t integer not null, primary key(user, id));
create table mien_sons(user integer not null references users(id) on delete cascade, sid text not null, file text not null references files(id), t integer not null, primary key(user, sid));
create index mien_sons_file on mien_sons(file);
`, `
alter table offers add column fx text;
`];
export function open(dir) {
  fs.mkdirSync(path.join(dir, 'fichiers'), { recursive: true }); const d = new DatabaseSync(path.join(dir, 'newlabs.db')); d.exec('pragma journal_mode=wal; pragma foreign_keys=on; pragma busy_timeout=4000; pragma synchronous=normal');
  let v = d.prepare('pragma user_version').get().user_version; if (v > M.length) { d.close(); throw new Error('Cette base vient d’une version plus récente de NewLabs. Mets le programme à jour, ou restaure une sauvegarde plus ancienne.'); } for (; v < M.length; v++) { d.exec('begin'); try { d.exec(M[v]); d.exec(`pragma user_version=${v + 1}`); d.exec('commit'); } catch (e) { d.exec('rollback'); throw e; } }
  const cache = new Map(), q = s => { let x = cache.get(s); if (!x) cache.set(s, (x = d.prepare(s))); return x; };
  return { raw: d, one: (s, ...a) => q(s).get(...a), all: (s, ...a) => q(s).all(...a), run: (s, ...a) => q(s).run(...a), tx: f => { d.exec('begin immediate'); try { const r = f(); d.exec('commit'); return r; } catch (e) { d.exec('rollback'); throw e; } }, close: () => { cache.clear(); d.close(); } };
}

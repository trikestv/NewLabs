// Canal chiffré, pour un serveur sans nom de domaine ni HTTPS : l'adresse reste en « http:// », mais mots de passe, jetons, messages et fichiers envoyés voyagent chiffrés.
// Principe : le serveur a une clé X25519 gardée dans `donnees/canal.json`. Chaque appareil tire une clé jetable, le serveur aussi ; les deux échanges donnent les clés de la session (HKDF, SHA-256), puis chaque demande et chaque réponse est scellée par ChaCha20-Poly1305 avec un numéro qui ne sert qu'une fois.
// L'autre bout est `apps/web/src/enveloppe.ts` : si l'un change, change l'autre.
import crypto from 'node:crypto'; import { EventEmitter } from 'node:events'; import fs from 'node:fs'; import path from 'node:path'; import { Readable, Writable } from 'node:stream';
const NOM = 'newlabs-canal-1', FIN = 0xffffffffffffffffn, FENETRE = 4096, b64 = b => Buffer.from(b).toString('base64url'), refus = (code, m) => Object.assign(new Error(m), { code });
const publique = x => crypto.createPublicKey({ key: { kty: 'OKP', crv: 'X25519', x }, format: 'jwk' }), nonce = n => { const b = Buffer.alloc(12); b.writeBigUInt64LE(BigInt(n), 4); return b; }, CC = 'chacha20-poly1305', T = { authTagLength: 16 };
/** La clé du serveur, créée une fois. Sa moitié publique se vérifie depuis l'application. */
export function cleServeur(dir) { const f = path.join(dir, 'canal.json'); let k; try { k = crypto.createPrivateKey({ key: JSON.parse(fs.readFileSync(f, 'utf8')), format: 'jwk' }); } catch { k = crypto.generateKeyPairSync('x25519').privateKey; fs.writeFileSync(f, JSON.stringify(k.export({ format: 'jwk' })), { mode: 0o600 }); } return { k, pub: k.export({ format: 'jwk' }).x }; }

/** Un « WebSocket » qui passe par le canal : l'appareil garde une demande ouverte, le serveur y répond dès qu'il a quelque chose à dire. */
class Direct extends EventEmitter {
  constructor() { super(); this.readyState = 1; this.bufferedAmount = 0; this.L = []; /* `n`, `c`, `at`… servent déjà à main.js */ this.num = 0; this.recu = 0; this.vu = Date.now(); this.attend = null; }
  send(x) { if (this.readyState !== 1) return; this.L.push([++this.num, x]); this.bufferedAmount += x.length; this.reveil(); }
  close(c = 1000) { if (this.readyState !== 1) return; this.readyState = 3; this.code = c; this.reveil(); this.emit('close', c); } terminate() { this.close(1006); }
  ping() { if (Date.now() - this.vu < 70e3) this.emit('pong'); }
  reveil() { const f = this.attend; this.attend = null; f?.(); }
  /** Ce que l'appareil n'a pas encore reçu. `a` : le dernier numéro qu'il a bien eu ; avant cela, rien n'est oublié. */
  async releve(a, coupe) { this.vu = Date.now(); while (this.L.length && this.L[0][0] <= a) this.bufferedAmount -= this.L.shift()[1].length; if (!this.L.length && this.readyState === 1) await new Promise(r => { this.reveil(); const h = setTimeout(() => { if (this.attend === f) this.attend = null; r(); }, 25e3), f = () => { clearTimeout(h); r(); }; this.attend = f; coupe(f); }); this.vu = Date.now(); return { n: this.num, L: this.L.map(x => x[1]), de: this.L[0]?.[0] ?? this.num + 1, ...(this.readyState !== 1 && { fin: this.code }) }; }
  /** `de` : numéro du premier message, pour ne pas en jouer un deux fois si l'appareil a dû recommencer. */
  recoit(de, L) { this.vu = Date.now(); L.forEach((x, i) => { if (de + i <= this.recu) return; this.recu = de + i; if (typeof x === 'string' && this.readyState === 1) this.emit('message', x); }); }
}

/** La réponse, scellée au fur et à mesure : un gros fichier ne passe jamais en entier par la mémoire. */
class Reponse extends Writable {
  constructor(r, S, n) { super(); this.r = r; this.S = S; this.n = n; this.H = {}; this.statusCode = 200; this.headersSent = false; r.on('close', () => { if (!this.writableFinished) this.destroy(); }); }
  setHeader(k, v) { this.H[k.toLowerCase()] = v; } writeHead(c, h = {}) { this.statusCode = c; for (const k in h) this.setHeader(k, h[k]); this.headersSent = true; return this; }
  tete() { if (this.c) return; this.headersSent = true; const j = Buffer.from(JSON.stringify({ s: this.statusCode, t: this.H['content-type'] ?? '' })), l = Buffer.alloc(4), n = Buffer.alloc(8); l.writeUInt32LE(j.length); n.writeBigUInt64LE(BigInt(this.n)); this.c = crypto.createCipheriv(CC, this.S.ks, nonce(this.n), T); this.c.setAAD(this.S.aad); this.r.writeHead(200, { 'Content-Type': 'application/octet-stream', 'Cache-Control': 'no-store' }); this.r.write(Buffer.concat([n, this.c.update(Buffer.concat([l, j]))])); }
  _write(b, e, cb) { this.tete(); if (this.r.write(this.c.update(b))) cb(); else this.r.once('drain', () => cb()); }
  _final(cb) { this.tete(); const f = this.c.final(); this.r.end(Buffer.concat([f, this.c.getAuthTag()]), () => cb()); }
  _destroy(e, cb) { if (!this.r.writableEnded) this.r.destroy(); cb(e); }
}

/**
 * `traite(q, r)` : la même fonction que pour le HTTPS. `branche(w)` : la même que pour un vrai WebSocket. `limite(ip)` lève une erreur s'il y a trop d'ouvertures.
 */
export function faitCanal(dir, { traite, branche, limite, ipOf }) {
  const { k, pub } = cleServeur(dir), S = new Map(), menage = setInterval(() => { const t = Date.now(); for (const [id, s] of S) if (t - s.vu > 864e5 && !s.D.size) S.delete(id); for (const s of S.values()) for (const [c, w] of s.D) if (w.readyState !== 1 && t - w.vu > 60e3) s.D.delete(c); }, 300e3); menage.unref();
  const lisTout = async (q, max) => { const L = []; let n = 0; for await (const c of q) { n += c.length; if (n > max) throw refus(413, 'Envoi trop lourd.'); L.push(c); } return Buffer.concat(L); };
  /** Première rencontre : deux clés jetables, une clé fixe, et la preuve que le serveur est bien celui de la clé fixe. */
  async function ouvre(q) {
    limite(ipOf(q)); let ce; try { ce = JSON.parse((await lisTout(q, 500)).toString('utf8')).e; if (typeof ce !== 'string' || Buffer.from(ce, 'base64url').length !== 32) throw 0; } catch { throw refus(400, 'Ouverture illisible.'); }
    const e = crypto.generateKeyPairSync('x25519'), se = e.publicKey.export({ format: 'jwk' }).x; let ikm; try { const p = publique(ce); ikm = Buffer.concat([crypto.diffieHellman({ privateKey: k, publicKey: p }), crypto.diffieHellman({ privateKey: e.privateKey, publicKey: p })]); } catch { throw refus(400, 'Ouverture illisible.'); }
    const sel = crypto.createHash('sha256').update(Buffer.concat([Buffer.from(NOM), ...[ce, pub, se].map(x => Buffer.from(x, 'base64url'))])).digest(), K = Buffer.from(crypto.hkdfSync('sha256', ikm, sel, NOM, 64)), id = crypto.randomBytes(16).toString('base64url'), s = { kc: K.subarray(0, 32), ks: K.subarray(32), aad: Buffer.from(id), vu: Date.now(), haut: 0, vus: new Set(), D: new Map() };
    if (S.size > 50000) S.delete(S.keys().next().value); S.set(id, s); const c = crypto.createCipheriv(CC, s.ks, nonce(FIN), T); c.setAAD(s.aad); c.final(); return { id, s: pub, e: se, ok: b64(c.getAuthTag()) };
  }
  /** Un numéro ne sert qu'une fois : une demande recopiée par quelqu'un sur le réseau est refusée. */
  const neuf = (s, n) => { if (!Number.isSafeInteger(n) || n < 1 || n <= s.haut - FENETRE || s.vus.has(n)) return false; s.vus.add(n); if (n > s.haut) s.haut = n; if (s.vus.size > FENETRE * 2) for (const x of s.vus) if (x <= s.haut - FENETRE) s.vus.delete(x); return true; };
  /** Rend le texte clair morceau par morceau. Le sceau n'est contrôlé qu'à la fin : qui lit doit aller jusqu'au bout avant d'agir. */
  async function* clair(q, s, vu) { let a = Buffer.alloc(0), d = null; for await (const c of q.iterator({ destroyOnReturn: false })) { a = a.length ? Buffer.concat([a, c]) : c; if (!d) { if (a.length < 8) continue; const n = Number(a.readBigUInt64LE(0)); if (!neuf(s, n)) throw refus(409, 'Demande déjà passée.'); vu(n); d = crypto.createDecipheriv(CC, s.kc, nonce(n), T); d.setAAD(s.aad); a = a.subarray(8); } if (a.length > 16) { yield d.update(a.subarray(0, a.length - 16)); a = a.subarray(a.length - 16); } } if (!d || a.length !== 16) throw refus(400, 'Demande coupée.'); d.setAuthTag(a); try { d.final(); } catch { throw refus(400, 'Demande abîmée.'); } }
  async function passe(id, q, r) {
    const s = S.get(id); if (!s) throw refus(410, 'Session finie.'); s.vu = Date.now(); let n = 0; const G = clair(q, s, x => (n = x)); let a = Buffer.alloc(0), l = -1; while (l < 0 || a.length < 4 + l) { const { value, done } = await G.next(); if (done) throw refus(400, 'Demande illisible.'); a = Buffer.concat([a, value]); if (l < 0 && a.length >= 4) { l = a.readUInt32LE(0); if (l > 20000) throw refus(400, 'Demande illisible.'); } }
    let h; try { h = JSON.parse(a.subarray(4, 4 + l).toString('utf8')); if (typeof h?.p !== 'string' || !/^(GET|POST|PUT|PATCH|DELETE)$/.test(h.m)) throw 0; } catch { throw refus(400, 'Demande illisible.'); } const debut = a.subarray(4 + l), R = new Reponse(r, s, n), envoi = h.m === 'POST' && /^\/api(\/v1)?\/files\?/.test(h.p); let corps, taille = 0;
    if (envoi) corps = (async function* () { if (debut.length) yield debut; yield* G; })(); else { const L = [debut]; let t = debut.length; for await (const c of G) { t += c.length; if (t > 16e6) throw refus(413, 'Envoi trop lourd.'); L.push(c); } corps = Buffer.concat(L); taille = corps.length; }
    if (h.p.startsWith('/direct')) return direct(s, h, corps, R);
    const Q = Object.assign(Readable.from(envoi ? corps : taille ? [corps] : []), { method: h.m, url: h.p, canal: true, socket: q.socket, headers: { host: q.headers.host, 'user-agent': q.headers['user-agent'], 'x-forwarded-for': q.headers['x-forwarded-for'], 'cf-connecting-ip': q.headers['cf-connecting-ip'], ...(typeof h.j === 'string' && h.j && { authorization: 'Bearer ' + h.j }), ...(typeof h.t === 'string' && h.t && { 'content-type': h.t }), 'content-length': String(taille || (envoi ? 1 : 0)) } }); await traite(Q, R); /* envoi refusé avant la fin : le reste est lu puis jeté, sinon la connexion casse et la personne ne voit jamais pourquoi */ if (envoi && !q.readableEnded) { Q.destroy(); q.resume(); }
  }
  async function direct(s, h, corps, R) { const dit = x => { R.setHeader('content-type', 'application/json'); R.end(JSON.stringify(x)); }, m = /^\/direct(?:\/([\w-]{8,40})(?:\?a=(\d+))?)?$/.exec(h.p), w = m?.[1] && s.D.get(m[1]);
    if (h.m === 'POST' && m && !m[1]) { if (s.D.size > 20) for (const [c, x] of s.D) if (x.readyState !== 1) s.D.delete(c); if (s.D.size > 20) { R.writeHead(429); return dit({}); } const c = crypto.randomBytes(12).toString('base64url'), x = new Direct(); s.D.set(c, x); branche(x); return dit({ c }); }
    if (!w) { R.writeHead(404); return dit({}); } if (h.m === 'GET') return dit(await w.releve(Number(m[2] ?? 0), f => R.on('close', f))); if (h.m === 'DELETE') { w.close(1000); s.D.delete(m[1]); return dit({}); }
    let x; try { x = JSON.parse(corps.toString('utf8')); } catch { x = null; } if (h.m === 'POST' && Array.isArray(x?.L) && Number.isSafeInteger(x.de)) w.recoit(x.de, x.L); dit({ n: w.recu }); }
  return { pub, ouvre, passe, taille: () => S.size, ferme: () => { clearInterval(menage); for (const s of S.values()) for (const w of s.D.values()) w.close(1001); } };
}

// Canal chiffré, côté appareil : l'autre bout est `apps/server/src/canal.js`, qui explique le principe. Sert quand l'adresse du serveur commence par « http:// ».
// Bibliothèques noble (MIT) plutôt que WebCrypto : sur une page ouverte en « http:// », les navigateurs cachent WebCrypto.
import { chacha20poly1305 } from '@noble/ciphers/chacha.js'; import { x25519 } from '@noble/curves/ed25519.js'; import { hkdf } from '@noble/hashes/hkdf.js'; import { sha256 } from '@noble/hashes/sha2.js';
const NOM = 'newlabs-canal-1', FIN = 0xffffffffffffffffn, tx = new TextEncoder(), rx = new TextDecoder();
export const b64 = (b: Uint8Array) => btoa(String.fromCharCode(...b)).replace(/\+/g, '-').replace(/\//g, '_').replace(/=+$/, ''), de64 = (s: string) => Uint8Array.from(atob(s.replace(/-/g, '+').replace(/_/g, '/')), c => c.charCodeAt(0));
export const colle = (...L: Uint8Array[]) => { const o = new Uint8Array(L.reduce((s, x) => s + x.length, 0)); let p = 0; for (const x of L) { o.set(x, p); p += x.length; } return o; };
const nonce = (n: number | bigint) => { const b = new Uint8Array(12); new DataView(b.buffer).setBigUint64(4, BigInt(n), true); return b; };
/** Le serveur n'a pas la clé attendue : on ne lui dit rien. */
export class AutreServeur extends Error { cle: string; constructor(cle: string) { super('autre serveur'); this.cle = cle; } }
export type Tete = { /** méthode */ m: string; /** chemin */ p: string; /** jeton */ j?: string; /** type du corps */ t?: string };
export class Canal {
  private n = 0; id: string; /** clé fixe du serveur */ cle: string; private kc: Uint8Array; private ks: Uint8Array;
  private constructor(id: string, cle: string, kc: Uint8Array, ks: Uint8Array) { this.id = id; this.cle = cle; this.kc = kc; this.ks = ks; }
  /** `poste` envoie un texte à `/api/v1/canal` et rend la réponse. `attendue` : la clé déjà connue de ce serveur. */
  static async ouvre(poste: (x: string) => Promise<{ id: string; s: string; e: string; ok: string }>, attendue = ''): Promise<Canal> {
    const e = x25519.utils.randomSecretKey(), ce = x25519.getPublicKey(e), r = await poste(JSON.stringify({ e: b64(ce) })); if (attendue && r.s !== attendue) throw new AutreServeur(r.s); const S = de64(r.s), se = de64(r.e);
    const K = hkdf(sha256, colle(x25519.getSharedSecret(e, S), x25519.getSharedSecret(e, se)), sha256(colle(tx.encode(NOM), ce, S, se)), tx.encode(NOM), 64), c = new Canal(r.id, r.s, K.slice(0, 32), K.slice(32)); /* seul celui qui a la clé fixe sait poser ce sceau */ chacha20poly1305(c.ks, nonce(FIN), tx.encode(c.id)).decrypt(de64(r.ok)); return c;
  }
  /** Scelle une demande. Son numéro ne sert qu'une fois. */
  scelle(h: Tete, corps?: Uint8Array): { n: number; x: Uint8Array } { const n = ++this.n, j = tx.encode(JSON.stringify(h)), l = new Uint8Array(12); new DataView(l.buffer).setBigUint64(0, BigInt(n), true); new DataView(l.buffer).setUint32(8, j.length, true); return { n, x: colle(l.subarray(0, 8), chacha20poly1305(this.kc, nonce(n), tx.encode(this.id)).encrypt(corps ? colle(l.subarray(8), j, corps) : colle(l.subarray(8), j))) }; }
  /** Ouvre la réponse à la demande `n`. Lève une erreur si un octet a changé en route. */
  ouvre(n: number, x: Uint8Array): { s: number; t: string; corps: Uint8Array } { const v = new DataView(x.buffer, x.byteOffset, x.length); if (x.length < 28 || v.getBigUint64(0, true) !== BigInt(n)) throw new Error('réponse abîmée'); const c = chacha20poly1305(this.ks, nonce(n), tx.encode(this.id)).decrypt(x.subarray(8)), l = new DataView(c.buffer, c.byteOffset, 4).getUint32(0, true); return { ...(JSON.parse(rx.decode(c.subarray(4, 4 + l))) as { s: number; t: string }), corps: c.subarray(4 + l) }; }
}

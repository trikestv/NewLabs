// Le fil entre l'application et son serveur. En HTTPS, les appels partent tels quels. En « http:// », ils passent par le canal chiffré (enveloppe.ts), y compris le direct.
import { AutreServeur, Canal } from './enveloppe.ts'; import { db } from './db.ts'; import { CLE } from './config.ts';
/** En « http:// », hors de cette machine (là, rien ne passe par un réseau). */
const nu = (u: string) => /^http:/.test(u) && !/^http:\/\/(localhost|127\.\d+\.\d+\.\d+|\[::1\])(:|\/|$)/.test(u);
/** Adresses en « https:// » dont le serveur dit « ferme » : un relais (Cloudflare) porte la page, mais lui parle en clair. Le canal protège cette fin de trajet. */
export const relais = new Set<string>();
/** Faut-il passer par le canal chiffré ? */
export const clair = (u: string) => nu(u) || relais.has(u);
/** Dans l'exe, une page sûre n'a pas le droit d'appeler du « http:// » : le programme Windows porte les demandes (reseau.rs). Android l'autorise pour ce serveur seulement. */
export const passage = (u: string): string => { const f = (window as any).__TAURI__?.core?.convertFileSrc; if (!nu(u) || !f) return u; try { return String(f('', 'reseau')).replace(/\/+$/, ''); } catch { return u; } };
let canaux = new Map<string, Promise<Canal>>(); /** Le serveur n'a plus la clé qu'on lui connaissait : réinstallé, ou quelqu'un se fait passer pour lui. */ export const change = new Set<string>();
const attends = (ms: number, s?: AbortSignal) => { const c = new AbortController(), h = setTimeout(() => c.abort(), ms); s?.addEventListener('abort', () => c.abort()); return { signal: c.signal, fin: () => clearTimeout(h) }; };
const ouvre = async (u: string): Promise<Canal> => {
  const k = 'canal:' + u, connue = CLE || ((await db.get(k).catch(() => null)) as string | null) || '', poste = async (x: string) => { const a = attends(8000); try { const r = await fetch(passage(u) + '/api/v1/canal', { method: 'POST', headers: { 'content-type': 'text/plain' }, body: x, signal: a.signal }); if (!r.ok) throw new Error('HTTP ' + r.status); return await r.json(); } finally { a.fin(); } };
  try { const c = await Canal.ouvre(poste, connue); if (!connue) await db.set(k, c.cle).catch(() => {}); return c; }
  catch (e) { if (!(e instanceof AutreServeur) || CLE) throw e; /* le jeton de l'ancien ne lui est jamais envoyé : il faudra se reconnecter, et l'écran le dit */ change.add(u); await db.set('jeton:' + u, null).catch(() => {}); await db.set(k, e.cle).catch(() => {}); return Canal.ouvre(poste, e.cle); }
};
export const canal = (u: string) => { let c = canaux.get(u); if (!c) { c = ouvre(u); canaux.set(u, c); c.catch(() => { if (canaux.get(u) === c) canaux.delete(u); }); } return c; };
/** Envoie des octets, avec la progression quand on la demande. */
const poste = (url: string, x: Uint8Array, o: { signal?: AbortSignal; on?: (x: number) => void }) => new Promise<{ s: number; b: Uint8Array }>((ok, non) => { const r = new XMLHttpRequest(); r.open('POST', url); r.responseType = 'arraybuffer'; r.setRequestHeader('content-type', 'text/plain'); if (o.on) r.upload.onprogress = e => e.lengthComputable && o.on!(e.loaded / e.total); r.onload = () => ok({ s: r.status, b: new Uint8Array(r.response ?? 0) }); r.onerror = () => non(new Error('réseau')); r.onabort = () => non(new DOMException('arrêt', 'AbortError')); o.signal?.addEventListener('abort', () => r.abort()); r.send(x as BodyInit as any); });
export type Demande = { j?: string; t?: string; corps?: Uint8Array | string; signal?: AbortSignal; on?: (x: number) => void };
/** Un appel, quel que soit le chemin. Une session oubliée par le serveur (redémarrage) est rouverte, une seule fois. */
export async function appelle(u: string, m: string, p: string, o: Demande = {}): Promise<Response> {
  if (!clair(u)) return fetch(u + p, { method: m, headers: { ...(o.j && { authorization: 'Bearer ' + o.j }), ...(o.t && { 'content-type': o.t }) }, body: o.corps as BodyInit | undefined, signal: o.signal });
  const corps = typeof o.corps === 'string' ? new TextEncoder().encode(o.corps) : o.corps; for (let k = 0; ; k++) { const c = await canal(u), { n, x } = c.scelle({ m, p, ...(o.j && { j: o.j }), ...(o.t && { t: o.t }) }, corps), r = await poste(`${passage(u)}/api/v1/canal/${c.id}`, x, o); if (r.s === 410 && !k) { canaux.delete(u); continue; } if (r.s !== 200) { let e = null; try { e = JSON.parse(new TextDecoder().decode(r.b)); } catch { /* réponse vide */ } return new Response(JSON.stringify(e), { status: r.s || 502, headers: { 'content-type': 'application/json' } }); } const y = c.ouvre(n, r.b); return new Response(y.s === 204 || y.s === 304 ? null : (y.corps as BodyInit), { status: y.s, headers: { 'content-type': y.t } }); }
}
/** Le direct. Même forme qu'un WebSocket : `net.ts` ne voit pas la différence. */
export interface Fil { onopen: (() => void) | null; onmessage: ((e: { data: any }) => void) | null; onclose: ((e: { code: number }) => void) | null; readyState: number; send(x: string): void; close(): void }
export const fil = (u: string): Fil => (clair(u) ? new FilChiffre(u) : (new WebSocket(u.replace(/^http/, 'ws') + '/ws') as unknown as Fil));
class FilChiffre implements Fil {
  onopen: Fil['onopen'] = null; onmessage: Fil['onmessage'] = null; onclose: Fil['onclose'] = null; readyState = 0; private c = ''; private a = 0; private q: string[] = []; private de = 1; private part = false; private stop = new AbortController();
  constructor(private u: string) { void this.vit(); }
  /** Une demande reste ouverte chez le serveur ; dès qu'il répond, une autre repart. Trois ratés de suite : le fil est coupé. */
  private async vit() { try { const r = await appelle(this.u, 'POST', '/direct'), x = await r.json(); if (!r.ok || !x.c) throw 0; this.c = x.c; } catch { this.finit(1006); return; } if (this.readyState !== 0) return; this.readyState = 1; this.onopen?.(); let rate = 0; while (this.readyState === 1) { try { const r = await appelle(this.u, 'GET', `/direct/${this.c}?a=${this.a}`, { signal: this.stop.signal }); if (!r.ok) { this.finit(1006); return; } const x = (await r.json()) as { n: number; de: number; L: string[]; fin?: number }; rate = 0; x.L.forEach((m, i) => { const n = x.de + i; if (n <= this.a) return; this.a = n; if (this.readyState === 1) this.onmessage?.({ data: m }); }); if (x.fin !== undefined) { this.finit(x.fin); return; } } catch { if (this.readyState !== 1) return; if (++rate >= 3) { this.finit(1006); return; } await new Promise(r => setTimeout(r, 700 * rate)); } } }
  send(x: string) { if (this.readyState !== 1) return; this.q.push(x); void this.vide(); }
  /** Un envoi à la fois : l'ordre des messages est garanti, et ceux d'un même instant partent ensemble. */
  private async vide() { if (this.part) return; this.part = true; try { while (this.q.length && this.readyState === 1) { const L = this.q.slice(0, 200), r = await appelle(this.u, 'POST', '/direct/' + this.c, { t: 'application/json', corps: JSON.stringify({ de: this.de, L }) }); if (!r.ok) throw 0; this.q.splice(0, L.length); this.de += L.length; } } catch { this.finit(1006); } finally { this.part = false; } }
  private finit(code: number) { if (this.readyState === 3) return; this.readyState = 3; this.stop.abort(); this.onclose?.({ code }); }
  close() { if (this.readyState === 3) return; const c = this.c; this.finit(1000); if (c) void appelle(this.u, 'DELETE', '/direct/' + c).catch(() => {}); }
}

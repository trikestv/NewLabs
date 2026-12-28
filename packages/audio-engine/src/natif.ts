// Moteur natif de l'application Windows : mêmes ordres que l'AudioWorklet, envoyés au programme par paquets. Format décrit dans packages/natif/src/proto.rs.
const inv = <T,>(c: string, a?: any): Promise<T> => (globalThis as any).__TAURI__.core.invoke(c, a);
export type Appareil = { id: string; nom: string; def: boolean };
export type NatInfos = { sr: number; trames: number; sortie: number; exclusif: boolean; nom: string; format: string };
export type NatChoix = { sortie: string; entree: string; exclusif: boolean; trames: number };
export const natDispo = () => !!(globalThis as any).__TAURI__;
export const natAppareils = () => inv<{ sorties: Appareil[]; entrees: Appareil[] }>('moteur_appareils');

export const natAvance = () => inv<number>('moteur_avance');
/** Export par le moteur natif : `n` échantillons à partir du temps `de`. */
export async function natRendu(q: any[][], sr: number, de: number, n: number) { const b = await (globalThis as any).__TAURI__.core.invoke('moteur_rendu', paquet(q), { headers: { 'x-sr': String(sr), 'x-de': String(de), 'x-n': String(n) } }) as ArrayBuffer, v = new DataView(b); return { lufs: v.getFloat64(0, true), tp: v.getFloat64(8, true), l: new Float32Array(b, 16, n), r: new Float32Array(b, 16 + n * 4, n) }; }

/** Range des ordres et leurs tableaux dans un seul paquet binaire. */
export function paquet(q: any[][]): Uint8Array {
  const T: (Float32Array | Int16Array)[] = []; let o = 0; const t = new TextEncoder().encode(JSON.stringify(q, (_, v) => { if (v instanceof Float32Array || v instanceof Int16Array) { const r = { [v instanceof Float32Array ? 'f' : 'i']: [o, v.length] }; T.push(v); o += Math.ceil(v.byteLength / 8) * 8; return r; } return typeof v === 'boolean' ? +v : v; }));
  const deb = Math.ceil((4 + t.length) / 8) * 8, u = new Uint8Array(deb + o); new DataView(u.buffer).setUint32(0, t.length, true); u.set(t, 4); let p = deb; for (const v of T) { u.set(new Uint8Array(v.buffer, v.byteOffset, v.byteLength), p); p += Math.ceil(v.byteLength / 8) * 8; } return u;
}
export function depaquet(b: ArrayBuffer): any[] {
  const n = new DataView(b).getUint32(0, true), deb = Math.ceil((4 + n) / 8) * 8; return JSON.parse(new TextDecoder().decode(new Uint8Array(b, 4, n)), (_, v) => (v && Array.isArray(v.f) && Object.keys(v).length === 1 ? new Float32Array(b, deb + v.f[0], v.f[1]) : v));
}
export class Natif {
  private q: any[][] = []; private occupe = false; private t: ReturnType<typeof setInterval> | null = null; private prevu = false; private dort = false; private k = 0; /** retard du micro, en secondes : celui de la carte, puis l'attente mesurée avant le moteur */ carte = 0; attente = 0; get micro() { return this.carte + this.attente; }
  private constructor(public infos: NatInfos, private recu: (d: any) => void) { this.t = setInterval(() => { /* au repos, deux relevés par seconde suffisent */ if (this.dort && ++this.k % 16) return; void this.tour(); }, 30); }
  static async ouvre(c: NatChoix, recu: (d: any) => void) { return new Natif(await inv<NatInfos>('moteur_ouvre', { sortie: c.sortie, exclusif: c.exclusif, trames: c.trames }), recu); }
  /** Arrête la carte son quand plus rien ne joue, ou la relance. */
  veille(on: boolean) { this.dort = on; this.envoie(['@veille', on ? 1 : 0]); }
  /** Les ordres d'un même geste partent ensemble, tout de suite après. */
  envoie(a: any[]) { this.q.push(a); if (!this.prevu) { this.prevu = true; queueMicrotask(() => { this.prevu = false; void this.tour(); }); } }
  /** Au plus 4 Mo par paquet : un gros instrument qui charge ne retient pas les notes jouées. */
  private lot() { let n = 0, i = 0; while (i < this.q.length && n < 4e6) { for (const x of this.q[i]) n += x instanceof Int16Array ? x.byteLength : Array.isArray(x) && x[0] instanceof Float32Array ? x.reduce((s: number, c: Float32Array) => s + c.byteLength, 0) : 0; i++; } return this.q.splice(0, i); }
  /** Un seul paquet en route à la fois : l'ordre des commandes est garanti. */
  private async tour() { if (this.occupe || !this.t) return; this.occupe = true; const q = this.lot(); try { for (const d of depaquet(await inv<ArrayBuffer>('moteur', paquet(q)))) { if (d.t === 'm') this.attente = d.mic ?? 0; if (this.t) this.recu(d); } } catch (e) { if (this.t) this.recu({ t: 'perdu', m: String((e as any)?.message ?? e) }); } finally { this.occupe = false; } if (this.q.length) void this.tour(); }
  /** Branche le micro choisi, ou le débranche avec `null`. */
  async entree(id: string | null) { const r = await inv<{ ms: number; nom: string }>('moteur_micro', { id }); this.carte = r.ms / 1000; return r; }
  async ferme() { if (this.t) clearInterval(this.t); this.t = null; this.q = []; await inv('moteur_ferme').catch(() => {}); }
}

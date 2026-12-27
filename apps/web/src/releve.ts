// Lecture d'un relevé bancaire (CSV, OFX, CAMT.053) pour y retrouver les références de commande. Tout se passe dans le navigateur : le relevé n'est envoyé nulle part.
export type Ligne = { texte: string; montants: number[] }; export type Attendu = { ref: string; montant: number };
const nu = (s: string) => s.toUpperCase().replace(/[^A-Z0-9]/g, '');
/** « 1 234,56 », « 1,234.56 », « -4.99 EUR » en centimes ; null si ce n'est pas un montant à deux décimales. */
export function centimes(s: string): number | null { const x = s.replace(/[\s\u00a0\u202f']|EUR|€/gi, ''), m = /^([+-]?)(\d{1,3}(?:[.,]\d{3})+|\d+)(?:[.,](\d{1,2}))?$/.exec(x); if (!m || (!m[3] && !/^[+-]?\d+$/.test(x))) return null; if (!m[3] && /[.,]/.test(x)) return null; const v = Number(m[2].replace(/[.,]/g, '')) * 100 + (m[3] ? Number(m[3].padEnd(2, '0')) : 0); return m[1] === '-' ? -v : v; }
/** Lignes d'un CSV : point-virgule, virgule ou tabulation, guillemets compris. */
export function csv(t: string): string[][] { const tete = t.split(/\r?\n/).slice(0, 12).join('\n'), sep = [';', '\t', ','].map(c => [c, tete.split(c).length] as const).sort((a, b) => b[1] - a[1])[0][0], L: string[][] = []; let l: string[] = [], c = '', q = false; for (let i = 0; i < t.length; i++) { const x = t[i]; if (q) { if (x === '"') { if (t[i + 1] === '"') { c += '"'; i++; } else q = false; } else c += x; } else if (x === '"' && !c.trim()) { q = true; c = ''; } else if (x === sep) { l.push(c); c = ''; } else if (x === '\n' || x === '\r') { if (x === '\r' && t[i + 1] === '\n') i++; l.push(c); L.push(l); l = []; c = ''; } else c += x; } if (c || l.length) { l.push(c); L.push(l); } return L.filter(x => x.some(y => y.trim())); }
const ent = (s: string) => s.replace(/&lt;/g, '<').replace(/&gt;/g, '>').replace(/&quot;/g, '"').replace(/&apos;/g, "'").replace(/&amp;/g, '&');
/** Mouvements d'un relevé, quel que soit son format. */
export function lire(t: string): Ligne[] {
  t = t.replace(/^\ufeff/, '');
  if (/<STMTTRN>/i.test(t)) return t.split(/<STMTTRN>/i).slice(1).map(b => { b = b.split(/<\/STMTTRN>|<\/BANKTRANLIST>/i)[0]; const v = (k: string) => ent(new RegExp(`<${k}>([^<\\r\\n]*)`, 'i').exec(b)?.[1].trim() ?? ''), m = centimes(v('TRNAMT')); return { texte: [v('NAME'), v('MEMO'), v('REFNUM'), v('CHECKNUM')].join(' '), montants: m === null ? [] : [m] }; });
  if (/<(\w+:)?Ntry[\s>]/.test(t)) return [...t.matchAll(/<(?:\w+:)?Ntry[\s>][\s\S]*?<\/(?:\w+:)?Ntry>/g)].map(([b]) => { const m = centimes(/<(?:\w+:)?Amt[^>]*>([^<]+)/.exec(b)?.[1] ?? ''), sort = /<(?:\w+:)?CdtDbtInd>\s*DBIT/.test(b); return { texte: ent(b.replace(/<[^>]+>/g, ' ')).replace(/\s+/g, ' '), montants: m === null ? [] : [sort ? -Math.abs(m) : m] }; });
  return csv(t).map(l => ({ texte: l.join(' '), montants: l.map(centimes).filter((x): x is number => x !== null) }));
}
export type Trouve = { ref: string; montant: number; ok: boolean };
/** Références attendues retrouvées dans le relevé. `ok` : le montant est le bon. Une sortie d'argent ne compte jamais. */
export function retrouve(L: Ligne[], A: Attendu[]): Trouve[] { const R = new Map<string, Trouve>(), N = L.map(l => ({ n: nu(l.texte), m: l.montants.filter(x => x > 0) })); for (const a of A) for (const l of N) if (l.m.length && l.n.includes(nu(a.ref))) { const ok = l.m.includes(a.montant), o = R.get(a.ref); if (!o || (!o.ok && ok)) R.set(a.ref, { ref: a.ref, montant: ok ? a.montant : l.m[0], ok }); } return [...R.values()]; }

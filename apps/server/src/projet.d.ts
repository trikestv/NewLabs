export type Op = { o: string; k?: string; v?: any; tid?: number; id?: string };
/** Un changement dit simplement : quoi (`q`), sur quelle piste, combien de fois, quel effet, quels clips. */
export type Fait = { q: string; tid?: number; piste?: string; n?: number; nom?: string; v?: string; fx?: string; cl?: string[] };
export function checkDoc<X>(d: X): X; export function applyOps(d: any, L: Op[]): Op[]; export function diffOps(a: any, b: any): Op[]; export function soundsOf(o: Op): Set<string>; export function raconte(d: any, L: Op[]): Fait[]; export function reunis(a: Fait[], b: Fait[]): Fait[];

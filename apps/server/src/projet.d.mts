export type Op = { o: string; k?: string; v?: any; tid?: number; id?: string };
export function checkDoc<X>(d: X): X; export function applyOps(d: any, L: Op[]): Op[]; export function diffOps(a: any, b: any): Op[]; export function soundsOf(o: Op): Set<string>;

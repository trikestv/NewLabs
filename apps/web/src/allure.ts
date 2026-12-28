// Allure de l'affichage : une seule boucle d'image pour tout le studio, rien n'est réécrit si rien ne change, et un mode allégé pour les petits ordinateurs.
export type Allure = 'auto' | 'leger' | 'complet';
/** Peu de cœurs ou peu de mémoire. */ const modeste = () => (navigator.hardwareConcurrency || 2) <= 4 || ((navigator as any).deviceMemory ?? 8) <= 4;
let choix: Allure = 'auto', peine = typeof navigator !== 'undefined' && modeste();
export const leger = () => choix === 'leger' || (choix === 'auto' && peine);
const montre = () => document.documentElement.classList.toggle('leg', leger());
export const regleAllure = (a: Allure) => { choix = a; montre(); };

const F = new Set<() => void>(); let on = false, der = 0, debut = 0, vues = 0, avant = 0, lentes = 0, jusqua = 0, vit = () => false;
/** Deux fois cinq secondes sous 33 images par seconde : l'ordinateur peine, l'affichage s'allège jusqu'à la prochaine ouverture. */
function mesure(n: number) { const d = n - avant; avant = n; if (d > 400 || peine || choix !== 'auto') { debut = n; vues = 0; return; } vues++; if (n - debut < 5000) return; lentes = (n - debut) / vues > 30 ? lentes + 1 : 0; debut = n; vues = 0; if (lentes >= 2) { peine = true; montre(); } }
/** Tout ce qui bouge dans le studio est dessiné ici, dans la même image. Sans lecture, sans son et sans geste, la boucle s'arrête : l'ordinateur se repose. */
const tour = (n: number) => { const v = vit(); if (!F.size || (!v && n > jusqua)) { on = false; return; } if (leger()) setTimeout(() => requestAnimationFrame(tour), 25); else requestAnimationFrame(tour); if (v) mesure(n); else avant = 0; if (leger() && n - der < 22) return; der = n; for (const f of F) f(); };
/** Relance la boucle un instant : un geste, un changement, un son. */
export const eveille = (ms = 500) => { jusqua = Math.max(jusqua, performance.now() + ms); if (!on && F.size) { on = true; requestAnimationFrame(tour); } };
/** `v` : l'application joue ou écoute, la boucle doit tourner. */
export const surveilleAllure = (v: () => boolean) => { vit = v; };
export function chaqueImage(f: () => void): () => void { F.add(f); eveille(); return () => { F.delete(f); }; }
if (typeof addEventListener === 'function') for (const e of ['pointerdown', 'pointermove', 'wheel', 'keydown', 'scroll', 'resize', 'focus']) addEventListener(e, () => eveille(), { capture: true, passive: true });

/** Écrit un texte seulement s'il change : au repos, l'écran n'est pas redessiné. */
export const ecris = (e: HTMLElement | null, t: string) => { if (!e) return; const n = e.firstChild; if (n && n.nodeType === 3 && !n.nextSibling) { if ((n as Text).data !== t) (n as Text).data = t; } else if (e.textContent !== t) e.textContent = t; };
const posees = new WeakMap<Element, Record<string, string>>();
/** Pareil pour un style. */
export const pose = (e: HTMLElement | null | undefined, k: string, v: string) => { if (!e) return; let m = posees.get(e); if (!m) posees.set(e, (m = {})); if (m[k] === v) return; m[k] = v; e.style.setProperty(k, v); };

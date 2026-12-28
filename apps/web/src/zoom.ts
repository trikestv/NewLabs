// Précision selon le zoom : pas de l'aimant, nom des pas, et partie visible des clips plus larges que l'écran.
import { create } from 'zustand';
/** Le pas le plus fin (un temps coupé en 2, 4, 8…) qui garde au moins `min` pixels à l'écran ; la mesure quand on est très loin. */
export const pasAuto = (ppb: number, sig: number, min = 6) => { if (ppb < min) return sig; let g = 1; while ((g / 2) * ppb >= min) g /= 2; return g; };
/** « 1/16 », « 1/8T », « Mesure » : la durée d'un pas, en fraction de ronde. */
export const nomPas = (g: number, sig: number, mesure: string) => (g >= sig ? mesure : Math.abs(g * 3 - 1) < 1e-6 ? '1/8T' : `1/${Math.round(4 / g)}`);
/** Trait suivant (`k` = 1) ou précédent (-1) de la grille, même en partant d'entre deux traits. Le moteur arrondit la tête à l'échantillon : à 5 % d'un cran près, elle est sur le trait. */
export const traitVoisin = (b: number, g: number, k: 1 | -1) => Math.max(0, (k > 0 ? Math.floor(b / g + 0.05) + 1 : Math.ceil(b / g - 0.05) - 1) * g);

/** Un clip plus large que `LARGE` pixels n'est dessiné que par la partie à l'écran : net à tout zoom, au lieu d'une image étirée. */
export const LARGE = 4000, BLOC = 1000;
type Vue = { /** blocs passés à gauche */ x: number; /** blocs à l'écran */ l: number };
export const useVue = create<Vue>(() => ({ x: 0, l: 2 }));
/** La timeline a défilé ou changé de largeur : rien n'est redessiné tant qu'on reste dans le même bloc. */
export const regarde = (gauche: number, large: number) => { const x = Math.floor(gauche / BLOC), l = Math.max(1, Math.ceil(large / BLOC)), v = useVue.getState(); if (v.x !== x || v.l !== l) useVue.setState({ x, l }); };
/** Partie d'un clip à dessiner, « début|fin » en pixels depuis son bord gauche : l'écran et un bloc de marge de chaque côté. Texte vide : tout le clip. */
export const fenetre = (v: Vue, gauche: number, w: number) => { if (w <= LARGE) return ''; const c = (n: number) => Math.max(0, Math.min(w, Math.round(n))), a = c((v.x - 1) * BLOC - gauche), b = c((v.x + v.l + 2) * BLOC - gauche); return `${a}|${Math.max(a, b)}`; };

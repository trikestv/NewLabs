// Les images de la communauté ne se téléchargent qu'en arrivant à l'écran. (Elles partent déjà légères : voir pickImage dans Ecouter.tsx, et images.js côté serveur.)
import { useEffect, useRef, useState, type CSSProperties } from 'react';
/** Déjà vues pendant cette visite : elles sont dans la réserve du navigateur, donc montrées sans attendre. */
const vues = new Set<string>(), suite = new WeakMap<Element, () => void>(); let guet: IntersectionObserver | null = null;
/** Une image vide garde la place et la forme : rien ne bouge quand la vraie arrive. */ const VIDE = 'data:image/gif;base64,R0lGODlhAQABAIAAAAAAAP///yH5BAEAAAAALAAAAAABAAEAAAIBRAA7';
/** Un seul guetteur pour toutes les images. Il les appelle un peu avant qu'elles n'entrent, y compris dans une liste qui défile toute seule (`scrollMargin`). */
const surveille = (e: Element, f: () => void) => { guet ??= new IntersectionObserver(L => { for (const x of L) if (x.isIntersecting) { const g = suite.get(x.target); suite.delete(x.target); guet!.unobserve(x.target); g?.(); } }, { rootMargin: '160px', scrollMargin: '160px' } as IntersectionObserverInit); suite.set(e, f); guet.observe(e); return () => { suite.delete(e); guet!.unobserve(e); }; };
/** Une image chargée au moment où on la voit. `pres` : à charger tout de suite, parce qu'elle est la prochaine. */
export function Img({ src, className, width, height, style, pres = false, alt = '' }: { src: string; className?: string; width?: number; height?: number; style?: CSSProperties; pres?: boolean; alt?: string }) {
  const r = useRef<HTMLImageElement>(null), libre = pres || vues.has(src) || src.startsWith('blob:') || typeof IntersectionObserver === 'undefined', [vu, setVu] = useState(''), [la, setLa] = useState(''), on = libre || vu === src;
  useEffect(() => { if (on || !r.current) return; return surveille(r.current, () => setVu(src)); }, [on, src]);
  return <img ref={r} className={(className ?? '') + (la === src || libre ? '' : ' imw')} src={on ? src : VIDE} alt={alt} width={width} height={height} style={style} decoding="async" onLoad={() => { if (on) { vues.add(src); setLa(src); } }} onError={() => setLa(src)} />;
}

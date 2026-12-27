// Contrôle d'une archive reçue : on lit la liste de ses fichiers, sans rien décompresser, et on refuse les programmes et les chemins pièges.
import fs from 'node:fs/promises'; import { Err } from './err.mjs';
const MAL = /\.(exe|scr|com|bat|cmd|ps1|psm1|vbs|vbe|js|jse|mjs|wsf|wsh|hta|msi|msp|msix|lnk|url|reg|dll|sys|cpl|jar|apk|app|dmg|pkg|deb|rpm|sh|command|html?|svg|xht|php|py|rb|pl|iso|img|docm|xlsm)$/i, non = m => { throw new Err(400, m); };
export async function zipSur(f, size) {
  const h = await fs.open(f, 'r'); try {
    const n = Math.min(size, 65557), b = Buffer.alloc(n); await h.read(b, 0, n, size - n); let e = -1; for (let i = n - 22; i >= 0; i--) if (b.readUInt32LE(i) === 0x06054b50) { e = i; break; } if (e < 0) non('Cette archive est abîmée.');
    const nb = b.readUInt16LE(e + 10), len = b.readUInt32LE(e + 12), off = b.readUInt32LE(e + 16); if (nb === 0xffff || off === 0xffffffff || len > 32e6 || off + len > size) non('Cette archive est illisible.'); if (nb > 20000) non('Cette archive contient trop de fichiers.');
    const c = Buffer.alloc(len); await h.read(c, 0, len, off); let p = 0, total = 0, vus = 0; while (p + 46 <= len && c.readUInt32LE(p) === 0x02014b50) { const drap = c.readUInt16LE(p + 8), x = c.readUInt32LE(p + 24), l = c.readUInt16LE(p + 28), nom = c.toString('utf8', p + 46, p + 46 + l); total += x; vus++; if (drap & 1) non('Une archive protégée par mot de passe ne peut pas être contrôlée.'); if (/(^|[\\/])\.\.([\\/]|$)|^[\\/]|^[a-z]:|\u0000/i.test(nom)) non('Cette archive contient un chemin interdit.'); if (MAL.test(nom.replace(/[. ]+$/, ''))) non(`Cette archive contient un fichier refusé : ${nom.split(/[\\/]/).at(-1).slice(0, 60)}`); if (/\.(zip|rar|7z|gz)$/i.test(nom)) non('Une archive dans une archive est refusée.'); p += 46 + l + c.readUInt16LE(p + 30) + c.readUInt16LE(p + 32); }
    if (vus !== nb) non('Cette archive est abîmée.'); if (total > 4e9 || total > size * 400 + 1e8) non('Cette archive est anormalement compressée.');
  } finally { await h.close(); }
}

// Virement bancaire : IBAN, référence et QR code. Aucun intermédiaire et aucune commission : l'argent va directement sur le compte du vendeur.
import crypto from 'node:crypto';
/** Sans I, L, O, U, 0 ni 1 : une référence recopiée à la main ne se confond pas. */
const ABC = 'ABCDEFGHJKMNPQRSTVWXYZ23456789';
export const refNeuve = () => 'NL' + Array.from({ length: 8 }, () => ABC[crypto.randomInt(ABC.length)]).join('');
export const nu = s => String(s ?? '').toUpperCase().replace(/[^A-Z0-9]/g, '');
/** Longueurs fixées par pays (zone SEPA). Ailleurs, un virement en euros n'est pas garanti sans frais. */
const LONG = { AD: 24, AT: 20, BE: 16, BG: 22, CH: 21, CY: 28, CZ: 24, DE: 22, DK: 18, EE: 20, ES: 24, FI: 18, FR: 27, GB: 22, GI: 23, GR: 27, HR: 21, HU: 28, IE: 22, IS: 26, IT: 27, LI: 21, LT: 20, LU: 20, LV: 21, MC: 27, MT: 31, NL: 18, NO: 15, PL: 28, PT: 25, RO: 24, SE: 24, SI: 19, SK: 24, SM: 27, VA: 22 };
/** Un IBAN juste : pays connu, bonne longueur, et clé de contrôle (reste 1 modulo 97). Une faute de frappe est donc refusée. */
export const ibanOk = s => { const x = nu(s); if (LONG[x.slice(0, 2)] !== x.length) return false; let r = 0; for (const c of x.slice(4) + x.slice(0, 4)) r = Number(String(r) + (c >= 'A' ? c.charCodeAt(0) - 55 : c)) % 97; return r === 1; };
export const bicOk = s => /^[A-Z]{6}[A-Z0-9]{2}([A-Z0-9]{3})?$/.test(nu(s));
export const joliIban = s => nu(s).replace(/(.{4})(?=.)/g, '$1 ');
/** Contenu du QR code de virement européen (EPC069-12, version 002) : l'appli de la banque y lit le compte, le montant et la référence. */
export const qrVirement = ({ titulaire, iban, bic = '', montant, ref }) => ['BCD', '002', '1', 'SCT', nu(bic), String(titulaire).replace(/[\r\n]+/g, ' ').slice(0, 70), nu(iban), 'EUR' + (montant / 100).toFixed(2), '', '', ref].join('\n');

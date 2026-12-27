// Paiements : appels à Stripe et vérification de ses messages. Aucune carte ne passe par NewLabs, tout se saisit chez Stripe.
import crypto from 'node:crypto';
/** Version de l'API fixée ici : une mise à jour côté Stripe ne change pas la forme des réponses. */
const VERSION = '2024-06-20';
const plat = (o, p = '', out = new URLSearchParams()) => { for (const [k, v] of Object.entries(o)) { if (v === undefined || v === null) continue; const n = p ? `${p}[${k}]` : k; if (typeof v === 'object') plat(v, n, out); else out.append(n, String(v)); } return out; };
export function makeStripe({ key, hook, base = 'https://api.stripe.com' }) {
  const call = async (m, path, body, idem) => {
    if (!key) throw Object.assign(new Error('Les paiements ne sont pas ouverts.'), { code: 409 }); const q = body && plat(body); let r;
    try { r = await fetch(base + path + (m === 'GET' && q ? '?' + q : ''), { method: m, headers: { authorization: 'Bearer ' + key, 'stripe-version': VERSION, ...(m !== 'GET' && { 'content-type': 'application/x-www-form-urlencoded', 'idempotency-key': idem ?? crypto.randomUUID() }) }, body: m === 'GET' ? undefined : q, signal: AbortSignal.timeout(20000) }); } catch (e) { throw Object.assign(new Error('Le service de paiement ne répond pas. Réessaie dans un instant.'), { code: 502, cause: e }); }
    const x = await r.json().catch(() => ({})); if (!r.ok) throw Object.assign(new Error('Le service de paiement a refusé la demande. Réessaie dans un instant.'), { code: 502, stripe: x?.error?.code ?? '', detail: `Stripe ${r.status} ${m} ${path} : ${x?.error?.message ?? ''}` }); return x;
  };
  return { on: !!(key && hook), test: /^(sk|rk)_test_/.test(key ?? ''), get: (p, b) => call('GET', p, b), post: (p, b, i) => call('POST', p, b ?? {}, i), del: p => call('DELETE', p),
    /** Un message n'est cru que si sa signature HMAC est juste et récente (5 minutes). */
    event(raw, head, t = Date.now()) {
      const P = String(head ?? '').split(',').map(x => x.split('=')), ts = P.find(x => x[0] === 't')?.[1], S = P.filter(x => x[0] === 'v1').map(x => x[1] ?? ''), non = () => { throw Object.assign(new Error('Signature refusée.'), { code: 400 }); };
      if (!hook || !/^\d+$/.test(ts ?? '') || Math.abs(t / 1000 - Number(ts)) > 300) non(); const h = crypto.createHmac('sha256', hook).update(ts + '.').update(raw).digest(); if (!S.some(s => /^[0-9a-f]{64}$/.test(s) && crypto.timingSafeEqual(h, Buffer.from(s, 'hex')))) non();
      try { return JSON.parse(raw.toString('utf8')); } catch { return non(); }
    } };
}

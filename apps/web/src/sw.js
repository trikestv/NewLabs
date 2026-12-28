// Travail hors connexion du site installé : l'interface est gardée à l'installation, les sons et modèles déjà ouverts sont gardés au passage. Rien de personnel ne passe par ici.
const V = '__V__', SHELL = 'newlabs-' + V, KEEP = 'newlabs-sons', FILES = __FILES__;
self.addEventListener('install', e => e.waitUntil(caches.open(SHELL).then(c => c.addAll(FILES))));
self.addEventListener('activate', e => e.waitUntil((async () => { for (const k of await caches.keys()) if (/^newlabs-\d/.test(k) && k !== SHELL) await caches.delete(k); await (await caches.open(KEEP)).delete(new URL('modeles/accords.bin', self.location.href).href); await self.clients.claim(); })()));
self.addEventListener('message', e => { if (e.data === 'go') void self.skipWaiting(); });
self.addEventListener('fetch', e => {
  const q = e.request, u = new URL(q.url), root = new URL('./', self.location.href); if (q.method !== 'GET' || u.origin !== root.origin || !u.pathname.startsWith(root.pathname) || q.headers.has('range')) return; const p = u.pathname.slice(root.pathname.length); if (/^(api|media|sw\.js)/.test(p)) return;
  // La page : le réseau d'abord, pour avoir la dernière version, sinon la copie gardée.
  if (q.mode === 'navigate') { e.respondWith(fetch(q).catch(async () => (await caches.match(new URL('index.html', root).href, { cacheName: SHELL })) ?? Response.error())); return; }
  const store = /^(assets\/|nl-worklet)/.test(p) || FILES.includes(p) ? SHELL : /^(biblio|sounds|rimes|modeles|compo)/.test(p) ? KEEP : null; if (!store) return;
  e.respondWith((async () => { const c = await caches.open(store), h = await c.match(q, { ignoreSearch: false }); if (h) return h; const r = await fetch(q); if (r.ok && r.status === 200) void c.put(q, r.clone()).catch(() => {}); return r; })());
});

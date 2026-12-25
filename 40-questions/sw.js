/* Hors connexion : le réseau d'abord, la copie gardée sinon. Caches des autres applis du site : ne pas y toucher. */
const C = 'pesidee-1.2-9R6x5bCJTc', F = ['./', 'a-propos/', 'manifest.webmanifest', 'icone.svg', 'icones/icone-192.png'];
self.addEventListener('install', (e) => e.waitUntil(caches.open(C).then((c) => c.addAll(F.map((f) => new Request(f, { cache: 'reload' })))).then(() => self.skipWaiting())));
self.addEventListener('activate', (e) => e.waitUntil(caches.keys().then((k) => Promise.all(k.filter((n) => n.startsWith('pesidee-') && n !== C).map((n) => caches.delete(n)))).then(() => self.clients.claim())));
self.addEventListener('fetch', (e) => {
  const u = new URL(e.request.url), base = new URL('./', location).pathname;
  if (e.request.method !== 'GET' || u.origin !== location.origin) return;
  const f = u.pathname === base || u.pathname === base + 'index.html' ? './' : u.pathname === base + 'a-propos/index.html' ? 'a-propos/' : F.find((x) => x !== './' && u.pathname === base + x);
  if (f) e.respondWith(fetch(e.request).catch(() => caches.open(C).then((c) => c.match(f)).then((r) => r || Response.error())));
});

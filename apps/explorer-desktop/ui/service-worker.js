/* E13 PWA stub — offline shell only; full sync in Lertivaint cloud (opt-in). */
const CACHE = "lertivaint-shell-v1";

self.addEventListener("install", (event) => {
  event.waitUntil(
    caches.open(CACHE).then((cache) =>
      cache.addAll(["./index.html", "./offline.html", "./styles.css", "./main.js"])
    )
  );
  self.skipWaiting();
});

self.addEventListener("fetch", (event) => {
  if (event.request.method !== "GET") return;
  event.respondWith(
    caches.match(event.request).then((cached) => cached || fetch(event.request))
  );
});

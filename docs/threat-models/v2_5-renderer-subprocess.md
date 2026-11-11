# Threat model v2.5 — renderer subprocess (mock engine)

**Kapsam:** Faz 2.5 — `explorer-renderer` ayrı süreç, henüz CEF yok.

| Kontrol | Durum |
|--------|--------|
| Renderer ayrı OS süreci | ✅ site başına subprocess |
| IPC şema doğrulama | ✅ `PROTOCOL_VERSION` |
| Gerçek JS sandbox | ❌ mock `navigation_committed` |
| CEF güncelleme kanalı | ❌ |

MVP WebView (Tauri) hâlâ demo yolu; üretim render için CEF + v2 site-per-process şart.

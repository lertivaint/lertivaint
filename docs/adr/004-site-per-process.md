# ADR-004: Site-per-process hedefi

**Durum:** Kabul edildi (hedef)  
**Tarih:** 2026-11-11

## Karar

Her site (host) için ayrı `RendererProcessId` atanır (`ProcessSupervisor`). Üretimda CEF ile fiziksel süreç eşlemesi Faz 3.5/CEF ile gelir.

## Şimdilik

Tauri MVP tek WebView — supervisor yalnızca test + API sözleşmesi.

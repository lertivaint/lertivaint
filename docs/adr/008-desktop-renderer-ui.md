# ADR-008: Desktop ↔ renderer subprocess + UI

**Durum:** Kabul edildi  
**Tarih:** 2026-11-11

## Karar

1. HTTPS gezinme: Tauri `RendererHost::navigate_tab` ile `explorer-renderer` senkronize.
2. `TabRenderMeta` omnibox altında gösterilir (paint_backend, frame boyutu).
3. `lertiva://` sekmeleri iframe yerine JSON önizleme paneli.

WebView iframe demosu kalır; subprocess metadata üretim yolunun kanıtı.

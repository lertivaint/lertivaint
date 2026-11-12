# Masaüstü ↔ mobil parite (E12)

| Yetenek | Masaüstü (v0.0.1) | Mobil MVP (Android) |
|---------|-------------------|---------------------|
| Omnibox / URL yükleme | `RendererHost`, CEF | `lertiva_mobile::navigate_stub` |
| OSR / sayfa yüzeyi | dma-buf, wgpu, Tauri texture | 360×640 BGRA stub checksum |
| Lertiva Zip/Arc/Page | Tam handler | Okuma — MVP sonrası |
| DevTools | Opt-in localhost | MVP dışı |
| Uzantılar | enterprise-v1 | MVP dışı |
| Güncelleme | imzalı kanal | mağaza / sideload — TBD |

Program gate: `lertiva_mobile::evaluate_mobile_production_gate()`.

MVP platform env: `LERTIVAINT_MOBILE_MVP_PLATFORM=android` (varsayılan) veya `ios`.

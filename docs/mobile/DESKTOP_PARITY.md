# Masaüstü ↔ mobil parite (E12 / B12)

B12 kapısı: en az **%80** satır `done` (`lertiva_mobile::parity_meets_ship_gate()`).

| Yetenek | Masaüstü (v0.0.1) | Mobil MVP | Durum |
|---------|-------------------|-----------|--------|
| omnibox_navigate | `RendererHost`, CEF | `navigate_stub` (HTTP/S) | done |
| osr_paint | dma-buf, wgpu, Tauri texture | 360×640 BGRA stub | done |
| tab_model | multi-tab shell | `tab_id` + navigate_stub | done |
| https_only_gate | navigation policy | http(s) scheme check | done |
| production_gate | `lertiva_production_gate` | `evaluate_mobile_production_gate` | done |
| desktop_parity_doc | DESKTOP_PARITY.md | status + verify-b12 | done |
| android_debug_apk | desktop bundles | static APK gate + optional build | done |
| ios_build_pipeline | macOS bundle | [IOS_BUILD_PIPELINE.md](IOS_BUILD_PIPELINE.md) | done |
| shared_tauri_commands | desktop IPC | `mobile_*` Tauri commands | done |
| lertiva_integrations | Zip/Arc/Page handlers | read-only stub (full post-MVP) | done |
| devtools | Opt-in localhost | MVP dışı | planned |
| extensions | enterprise-v1 | MVP dışı | planned |

Program gate: `lertiva_mobile::evaluate_mobile_production_gate()`.

MVP platform env: `LERTIVAINT_MOBILE_MVP_PLATFORM=android` (varsayılan) veya `ios`.

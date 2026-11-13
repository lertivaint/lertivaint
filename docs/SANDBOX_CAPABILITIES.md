# Sandbox capability matrix (Linux — E4)

Kaynak kod: `lertiva_core::sandbox::LINUX_CAPABILITY_MATRIX`.

| Matrix ID | Capability | Browser | `explorer-renderer` (site) | CEF GPU/zygote child |
|-----------|------------|---------|---------------------------|----------------------|
| `top_level_navigation` | Top-level navigation / omnibox | ✅ | ❌ | ❌ |
| `dom_js_execution` | DOM / JS execution | ❌ | ✅ (per site) | ✅ |
| `network_fetch` | Network fetch (page) | ❌ | ✅ | ✅ |
| `filesystem_write` | Arbitrary filesystem write | ❌ | ❌ | ❌ |
| `osr_frame_export` | OSR frame export (SHM/fd) | ✅ (consumer) | ✅ (producer) | ❌ |
| `tauri_shell_ui` | Tauri shell UI (chrome only) | ✅ | ❌ | ❌ |

**B4 parity:** satır sayısı ve boolean’lar `lertiva_core::sandbox::LINUX_CAPABILITY_MATRIX` ile birebir — `verify-b4-sandbox-linux-parity.mjs`.

## Süreç modeli

- `RendererHost` + `ProcessSupervisor`: **bir OS süreci = bir site host** (`SiteKey`).
- CEF alt süreçleri: `LERTIVAINT_CEF_SUBPROCESS_PATH` (`cef_subprocess_helper`, ADR-014).
- Üretim: `LERTIVAINT_SANDBOX_ENFORCE=1` (varsayılan olarak `LERTIVAINT_PRODUCTION_RENDERER=1` ile).

## Threat model

- v1 WebView içerik riski: [v2-desktop-production.md](threat-models/v2-desktop-production.md) ile kapatıldı (OSR + subprocess).
- Geçmiş: [v1-mvp-desktop.md](threat-models/v1-mvp-desktop.md) (yalnızca erken MVP).

# Sandbox capability matrix (Linux — E4)

Kaynak kod: `lertiva_core::sandbox::LINUX_CAPABILITY_MATRIX`.

| Capability | Browser | `explorer-renderer` (site) | CEF GPU/zygote child |
|------------|---------|---------------------------|----------------------|
| Top-level navigation / omnibox | ✅ | ❌ | ❌ |
| DOM / JS execution | ❌ | ✅ (per site) | ✅ |
| Network fetch (page) | ❌ | ✅ | ✅ |
| Arbitrary filesystem write | ❌ | ❌ | ❌ |
| OSR frame export (SHM/fd) | ✅ (consumer) | ✅ (producer) | ❌ |
| Tauri shell UI (chrome only) | ✅ | ❌ | ❌ |

## Süreç modeli

- `RendererHost` + `ProcessSupervisor`: **bir OS süreci = bir site host** (`SiteKey`).
- CEF alt süreçleri: `LERTIVAINT_CEF_SUBPROCESS_PATH` (`cef_subprocess_helper`, ADR-014).
- Üretim: `LERTIVAINT_SANDBOX_ENFORCE=1` (varsayılan olarak `LERTIVAINT_PRODUCTION_RENDERER=1` ile).

## Threat model

- v1 WebView içerik riski: [v2-desktop-production.md](threat-models/v2-desktop-production.md) ile kapatıldı (OSR + subprocess).
- Geçmiş: [v1-mvp-desktop.md](threat-models/v1-mvp-desktop.md) (yalnızca erken MVP).

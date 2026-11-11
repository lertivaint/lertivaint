# ADR-012: CEF windowless embed (OnPaint → IPC)

## Durum

Kabul — geliştirici makinesi spike; CI binary içermez.

## Karar

1. Native shim `native/cef_osr_shim` (`liblertiva_cef_osr.so`) CEF C API ile `cef_browser_host_create_browser_sync` + `on_paint`.
2. Rust `lertiva-cef-shim` dlopen + `navigate_osr_paint` BGRA kopyası.
3. `LERTIVAINT_PAINT_BACKEND=cef-embed` + feature `cef-embed` → `CefEmbedEngine` → `cef_osr::ingest_on_paint_bgra` (`bgra8_cef_onpaint`).
4. `LERTIVAINT_PAINT_BACKEND=cef` → yalnızca dlopen `cef_api_hash` (ADR-007).

## Gerekçe

libcef’i CI’da link etmiyoruz; shim ayrı derlenir (`scripts/build-cef-osr-shim.mjs`).

## Kısıtlar

- CEF sürümü ile struct ABI eşleşmeli; ilk test Linux Standard 64.
- Çoklu süreç / GPU alt süreçleri explorer-renderer ile henüz tam izole değil.

## Sonraki

Tauri texture upload, subprocess model, macOS/Windows shim.

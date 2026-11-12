# ADR-457: E3 gerçek motor — cef-embed prod + osr-e2e staging

## Durum

Kabul edildi (Program %100 / E3).

## Karar

- `explorer-renderer` üretim yolu: `RendererHost` → `apply_production_renderer_env` → `cef-embed` (shim varsa) + OSR `OnPaint` (`bgra8_cef_onpaint`).
- Staging ve production deploy ortamları varsayılan profil **`osr-e2e`** (`profile-by-env.json`).
- `explorer-desktop` başında `bootstrap_desktop_engine_environment()` — production renderer + Tauri/wgpu texture presetleri (ADR-063/065).
- CI: `scripts/verify-e3-engine.mjs`.

## Doğrulama

```bash
node scripts/verify-e3-engine.mjs
```

CEF shim dosyası yoksa child `mock`/`cef-embed-error` ile düşer; tam sayfa render için `LERTIVAINT_CEF_SHIM_PATH` gerekir (`docs/CEF_BUILD.md`).

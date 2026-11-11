# CEF geliştirici kurulumu (FFI spike)

CI CEF binary içermez. Yerel spike:

1. [CEF builds](https://cef-builds.spotifycdn.com/index.html) — Linux 64 **Standard** distribution.
2. Çıkart: `third_party/cef/` (`libcef.so`, `Resources/`, …).
3. `node scripts/verify-cef.mjs`
4. Derle renderer:

```bash
cargo build -p explorer-renderer --features cef-ffi
LERTIVAINT_PAINT_BACKEND=cef LERTIVAINT_CEF_ROOT=third_party/cef \
  target/debug/explorer-renderer
```

Omnibox yerine IPC: `navigate` JSON satırı; yanıtta `cef_api_hash` dolu olmalı.

Tam embed (pencere, mesaj döngüsü) sonraki faz.

## OSR OnPaint (spike)

`crates/lertiva-renderer/src/engine/cef_osr.rs`:

- `ingest_on_paint_bgra` — gelecekteki `CefRenderHandler::on_paint` → IPC `osr_preview_*`.
- `synthetic_paint_from_api_hash` — dlopen probe yolu (şu an `cef-dlopen` navigate).

`cargo test -p lertiva-renderer` OSR downscale/metadata testlerini default feature ile çalıştırır.

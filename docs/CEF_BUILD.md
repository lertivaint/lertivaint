# CEF geliştirici kurulumu

CI CEF binary içermez. İki backend:

| `LERTIVAINT_PAINT_BACKEND` | Feature | Davranış |
|---------------------------|---------|----------|
| `cef` | `cef-ffi` | dlopen `cef_api_hash` (ADR-007) |
| `cef-embed` | `cef-embed` | OSR `OnPaint` → IPC (`bgra8_cef_onpaint`) |

## Kurulum

1. [CEF builds](https://cef-builds.spotifycdn.com/index.html) — Linux 64 **Standard** distribution.
2. Çıkart: `third_party/cef/` (`libcef.so`, `Resources/`, …).
3. `node scripts/verify-cef.mjs`

### dlopen probe

```bash
cargo build -p explorer-renderer --features cef-ffi
LERTIVAINT_PAINT_BACKEND=cef LERTIVAINT_CEF_ROOT=third_party/cef \
  target/debug/explorer-renderer
```

### Gerçek OSR (CefBrowserHost + OnPaint)

```bash
node scripts/build-cef-osr-shim.mjs
export LERTIVAINT_CEF_SHIM_PATH=$PWD/target/cef-shim/build/liblertiva_cef_osr.so
export LERTIVAINT_CEF_SUBPROCESS_PATH=$PWD/target/cef-shim/build/cef_subprocess_helper
cargo build -p explorer-renderer --features cef-embed
LERTIVAINT_PAINT_BACKEND=cef-embed \
LERTIVAINT_CEF_ROOT=third_party/cef \
LD_LIBRARY_PATH=third_party/cef/Release \
  target/debug/explorer-renderer
```

`explorer-renderer` başında CEF alt süreç rolündeyse erken çıkar; browser rolünde `init2` helper yolunu kullanır (ADR-014).

IPC `navigate` yanıtında `paint_backend=cef-embed:…`, `osr_pixel_format=bgra8_cef_onpaint`.

Üretim ortamı: [CEF_PRODUCTION.md](CEF_PRODUCTION.md).

## Kod

- `native/cef_osr_shim/` — CEF C API, `lertiva_cef_osr_navigate` + `on_paint`
- `lertiva-cef-shim` — Rust dlopen
- `cef_osr::ingest_on_paint_bgra` — BGRA → base64 preview

ADR-012.

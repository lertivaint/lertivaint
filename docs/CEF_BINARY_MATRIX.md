# CEF binary matrisi (B3)

CI binary içermez; üretim/staging **pin** ve platform matrisi burada tanımlıdır.

| Platform | Dağıtım | Pin (hedef) | Doğrulama |
|----------|---------|-------------|-----------|
| Linux x86_64 | Standard 64 | `131.3.5+g4c0a8c+chromium-131.0.6778.264` (örnek; güncelleme prosedürü aşağıda) | `verify-b3-cef-linux-smoke.mjs` + `run-cef-linux-native-smoke.sh` |
| Win x64 | Standard | `131.3.5+g4c0a8c+chromium-131.0.6778.264` (PF03) | `run-cef-windows-native-smoke.sh` |
| **macOS arm64** | Standard | **`132.3.2+g4997b2f+chromium-132.0.6834.161`** (Dβ2 / R3 — Spotify CDN'de doğrulanmış) | `resolve-cef-macos-download.mjs` + `download-cef-macos.sh` |
| **macOS x86_64** (Big Sur Intel) | Standard | Aynı pin | `download-cef-macos.sh` → `mac-r3-cef-pipeline.sh` |

## Ortam

| Değişken | Amaç |
|----------|------|
| `LERTIVAINT_CEF_PIN` | Beklenen sürüm etiketi (smoke + doküman eşleşmesi) |
| `LERTIVAINT_CEF_ROOT` | Extract kökü (`docs/CEF_BUILD.md`) |
| `LERTIVAINT_CEF_SHIM_PATH` | `liblertiva_cef_osr.so` (Linux) · `liblertiva_cef_osr.dylib` (macOS) |
| `LERTIVAINT_PRODUCTION_RENDERER_PROFILE` | `osr-e2e` staging varsayılan |

## Smoke (CI / PR)

Mock backend ile:

```bash
bash scripts/run-cef-production-smoke.sh
node scripts/verify-b3-cef-production-smoke.mjs
```

Fixture URL listesi: `testdata/cef/production-smoke-urls.json`.

macOS (yerel, CEF kurulu):

```bash
bash scripts/run-cef-macos-native-smoke.sh
```

Pin güncellemesi: CEF sürümü değişince bu dosya + `LERTIVAINT_CEF_PIN` + ADR-012 notu birlikte güncellenir.

macOS indirme: `download-cef-macos.sh` pin'i [index.json](https://cef-builds.spotifycdn.com/index.json) ile çözer; CDN URL'de `+` → `%2B` kullanılır. `LERTIVAINT_CEF_PIN=auto` en güncel **stable** Standard seçer.

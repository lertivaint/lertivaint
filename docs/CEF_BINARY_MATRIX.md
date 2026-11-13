# CEF binary matrisi (B3)

CI binary içermez; üretim/staging **pin** ve platform matrisi burada tanımlıdır.

| Platform | Dağıtım | Pin (hedef) | Doğrulama |
|----------|---------|-------------|-----------|
| Linux x86_64 | Standard 64 | `LERTIVAINT_CEF_PIN=131.3.5+g4c0a8c+chromium-131.0.6778.264` (örnek; güncelleme prosedürü aşağıda) | `verify-b3` + yerel `third_party/cef` |
| Win x64 | (plan) | B3.1 | — |
| macOS arm64 | (plan) | B3.1 | — |

## Ortam

| Değişken | Amaç |
|----------|------|
| `LERTIVAINT_CEF_PIN` | Beklenen sürüm etiketi (smoke + doküman eşleşmesi) |
| `LERTIVAINT_CEF_ROOT` | Extract kökü (`docs/CEF_BUILD.md`) |
| `LERTIVAINT_CEF_SHIM_PATH` | `liblertiva_cef_osr.so` |
| `LERTIVAINT_PRODUCTION_RENDERER_PROFILE` | `osr-e2e` staging varsayılan |

## Smoke (CI / PR)

Mock backend ile:

```bash
bash scripts/run-cef-production-smoke.sh
node scripts/verify-b3-cef-production-smoke.mjs
```

Fixture URL listesi: `testdata/cef/production-smoke-urls.json`.

Pin güncellemesi: CEF sürümü değişince bu dosya + `LERTIVAINT_CEF_PIN` + ADR-012 notu birlikte güncellenir.

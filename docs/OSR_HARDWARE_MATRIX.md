# OSR donanım matrisi (B5)

**B5 kapanışı:** `e2e_wired` unit smoke + perf sabiti; GPU runner’da `LERTIVAINT_OSR_E2E_REQUIRE_GPU=1` zorunlu.

## CI davranışı

| Ortam | `LERTIVAINT_OSR_E2E_REQUIRE_GPU` | Sonuç |
|-------|----------------------------------|--------|
| GitHub `ubuntu-latest` (varsayılan) | unset / `0` | `run-osr-e2e-wired-smoke.sh` — unit testler, **documented skip** GPU |
| GPU runner | `1` | `/dev/dri/renderD128` veya `LERTIVAINT_OSR_GPU_RUNNER` gerekli |

## Referans profiller

| Profil | OS | GPU yolu | Doğrulama | Durum |
|--------|-----|----------|-----------|--------|
| R1 | Linux x86_64 | Vulkan dmabuf + `e2e_wired` | `cef_scm_wgpu_e2e_wired` test | **verified** (unit) |
| R2 | Linux x86_64 | SHM/fd CPU fallback | `cpu_fallback_available` + `OSR_PRODUCTION.md` | **verified** |
| R3 | Win/macOS | Tauri external texture | plan | B5.1 |

## Perf budget (B5)

- `OSR_FRAME_SUBMIT_TO_PRESENT_BUDGET_MS` = **33** (`docs/PERFORMANCE_BUDGET.md`, `check-perf-budget.mjs`)

```bash
bash scripts/run-osr-e2e-wired-smoke.sh
node scripts/verify-b5-osr-product.mjs
```

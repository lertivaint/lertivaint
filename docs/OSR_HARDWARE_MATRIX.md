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
| R3 | macOS arm64 (Dβ3) | Tauri external texture + Metal gate | `evaluate_macos_osr_r3_gate` + env below | **verified** (unit) |
| R3w | Windows x64 (PF04) | Tauri external texture + D3D12 gate | `evaluate_windows_osr_r3w_gate` | **verified** (unit) |

**Windows R3w ortam:**

| Değişken | Amaç |
|----------|------|
| `LERTIVAINT_WINDOWS_D3D12_EXTERNAL_TEXTURE` | D3D12 harici texture yolu |
| `LERTIVAINT_TAURI_WGPU_EXTERNAL_TEXTURE` | Tauri ↔ wgpu dış texture |
| `LERTIVAINT_OSR_SHM` | CPU fallback |

**macOS R3 ortam (Dβ3):**

| Değişken | Amaç |
|----------|------|
| `LERTIVAINT_MACOS_METAL_EXTERNAL_TEXTURE` | Metal yolu etkin |
| `LERTIVAINT_TAURI_WGPU_EXTERNAL_TEXTURE` | Tauri ↔ wgpu dış texture |
| `LERTIVAINT_OSR_SHM` | CPU fallback (zorunlu yedek) |

```bash
bash scripts/run-osr-macos-beta-smoke.sh
```

## Perf budget (B5)

- `OSR_FRAME_SUBMIT_TO_PRESENT_BUDGET_MS` = **33** (`docs/PERFORMANCE_BUDGET.md`, `check-perf-budget.mjs`)

```bash
bash scripts/run-osr-e2e-wired-smoke.sh
node scripts/verify-b5-osr-product.mjs
```

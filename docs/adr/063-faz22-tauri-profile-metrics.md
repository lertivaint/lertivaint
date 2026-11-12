# ADR-063: Faz 22 — Tauri E2E texture view, production profile, SigV4 metrics

## Durum

Kabul — spike.

## Karar

1. Tauri `stage_osr_gpu_e2e_texture_view` → `OsrGpuE2eTextureView` (stage + E2E bind + metrics snapshot).
2. `LERTIVAINT_PRODUCTION_RENDERER_PROFILE=osr-e2e` → preset OSR/E2E env on production renderer child.
3. `LERTIVAINT_OSR_E2E_METRICS=1` → SigV4 presign + E2E wired counters in `lertiva_core::osr_e2e_metrics`.

## Sonraki

ADR-064 (Faz 23): Tauri wgpu external, profile matrix, HTTP metrics export.

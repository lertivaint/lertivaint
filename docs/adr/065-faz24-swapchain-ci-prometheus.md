# ADR-065: Faz 24 — Swapchain present, profile CI matrix, Prometheus

## Durum

Kabul — spike.

## Karar

1. `LERTIVAINT_TAURI_WGPU_SWAPCHAIN_PRESENT=1` + external texture spike → `tauri_wgpu_swapchain_present_spike`.
2. `rust-matrix` job `profile-verify` runs `verify-production-renderer-profiles.mjs` per profile.
3. `GET /v1/metrics/prometheus` exports `lertivaint_osr_e2e_*` counters when `OSR_E2E_METRICS=1`.

## Sonraki

Real Tauri wgpu surface swapchain; Grafana dashboard; profile-aware integration smoke.

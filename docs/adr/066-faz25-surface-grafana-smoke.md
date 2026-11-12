# ADR-066: Faz 25 — Surface swapchain, Grafana, profile smoke

## Durum

Kabul — spike.

## Karar

1. `LERTIVAINT_TAURI_WGPU_SURFACE_SWAPCHAIN=1` → `tauri_wgpu_surface_swapchain_spike` (above swapchain present).
2. `docs/grafana/osr-e2e-dashboard.json` scrapes `lertivaint_osr_e2e_*` from `/v1/metrics/prometheus`.
3. `GET /v1/status/renderer-profile` + `scripts/smoke-integration-production-profiles.mjs` for `osr-e2e` / `store-sigv4`.

## Sonraki

Live wgpu surface attach to Tauri window; Grafana Cloud export; profile matrix in `check` workflow.

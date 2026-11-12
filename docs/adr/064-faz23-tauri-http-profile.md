# ADR-064: Faz 23 — Tauri wgpu external, profile matrix, HTTP metrics

## Durum

Kabul — spike.

## Karar

1. `LERTIVAINT_TAURI_WGPU_EXTERNAL_TEXTURE=1` + E2E wired → `tauri_wgpu_external_texture_spike` GPU stage.
2. `production_renderer_profile_catalog` + `store-sigv4` / `osr-e2e` presets documented in CEF_PRODUCTION.
3. `GET /v1/metrics/osr-e2e` on integration HTTP when `OSR_E2E_METRICS=1`.

## Sonraki

Wgpu swapchain present in Tauri; multi-profile CI matrix; Prometheus scrape adapter.

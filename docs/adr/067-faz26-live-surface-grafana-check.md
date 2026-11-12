# ADR-067: Faz 26 — Live surface, Grafana Cloud, check profile matrix

## Durum

Kabul — spike.

## Karar

1. `LERTIVAINT_TAURI_WGPU_SURFACE_LIVE=1` → `tauri_wgpu_surface_live_spike` + Tauri `stage_osr_gpu_live_surface_view`.
2. `LERTIVAINT_GRAFANA_CLOUD_EXPORT=1` → `/v1/status/grafana-cloud`, `export-grafana-dashboard.mjs`, `docs/grafana/cloud-export.md`.
3. `check.yml` jobs: `renderer-profile-matrix`, `integration-profile-smoke`.

## Sonraki

ADR-068 (Faz 27): window present spike, Grafana alerts, deploy profile env.

# ADR-068: Faz 27 — Window present, Grafana alerts, deploy profile

## Durum

Kabul — spike.

## Karar

1. `LERTIVAINT_TAURI_WGPU_WINDOW_PRESENT=1` → `tauri_wgpu_window_present_spike` + `stage_osr_gpu_window_present_view`.
2. `docs/grafana/osr-e2e-prometheus-alerts.yml` bundled in `export-grafana-dashboard.mjs`.
3. `deploy.yml` `renderer_profile` input → `deploy-renderer-profile.env`; webhook JSON includes profile; `GET /v1/status/deploy-profile`.

## Sonraki

Hardware-accelerated Tauri present hook; alert notification channels; deploy secret profile per environment.

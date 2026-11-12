# ADR-069: Faz 28 — HW present hook, alert channels, deploy env secrets

## Durum

Kabul — spike.

## Karar

1. `LERTIVAINT_TAURI_WGPU_HW_PRESENT=1` → `tauri_wgpu_hw_present_spike` + `stage_osr_gpu_hw_present_view`.
2. `LERTIVAINT_GRAFANA_ALERT_CHANNELS=1` + `LERTIVAINT_GRAFANA_ALERT_CHANNEL` → `/v1/status/grafana-alerts`; `notify` labels on Prometheus rules; `alert-notification-channels.example.json`.
3. `LERTIVAINT_DEPLOY_ENV` + `DEPLOY_RENDERER_PROFILE` secret + `docs/deploy/profile-by-env.json`.

## Sonraki

ADR-070 (Faz 29): Vulkan present queue, Grafana contact API, deploy environment matrix.

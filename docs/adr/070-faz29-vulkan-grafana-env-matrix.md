# ADR-070: Faz 29 — Vulkan present queue, Grafana contact API, deploy env matrix

## Durum

Kabul — spike.

## Karar

1. `LERTIVAINT_VULKAN_PRESENT_QUEUE=1` → `vulkan_present_queue_spike` + `stage_osr_gpu_vulkan_present_view`.
2. `LERTIVAINT_GRAFANA_CONTACT_API=1` → `/v1/status/grafana-contact-provision`; `contact-point-provision.example.json`.
3. `deploy.yml` matrix `production` / `staging` environments with per-env profile secrets.

## Sonraki

Real `vkQueuePresentKHR` call path; Grafana API apply script; environment protection rules.

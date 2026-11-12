# ADR-083: Faz 42 — Present timing, audit legal hold, drift incident.io

## Durum

Kabul — spike.

## Karar

1. `LERTIVAINT_VULKAN_PRESENT_TIMING=1` → `VkPresentTimesInfoGOOGLE` p95 spike (`vulkan_present_timing_spike`, `stage_osr_gpu_vk_present_timing_view`).
2. `apply-grafana-audit-legal-hold.mjs` + `LERTIVAINT_GRAFANA_AUDIT_LEGAL_HOLD` for object-lock compliance hold.
3. `bridge-branch-drift-incidentio.mjs` + `INCIDENT_IO_WEBHOOK_URL` in `branch-protection-sync`.

## Sonraki

Vulkan present mode FIFO; audit MFA delete lock; drift Zenduty webhook.

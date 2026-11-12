# ADR-108: Faz 67 — Wait idle barrier, restore point expiry notify, drift Incident.io timeline note

## Durum

Kabul — spike.

## Karar

1. `LERTIVAINT_VULKAN_PRESENT_WAIT_IDLE_BARRIER=1` → wait idle barrier spike (`vulkan_present_wait_idle_barrier_spike`, `stage_osr_gpu_vk_present_wait_idle_barrier_view`).
2. `notify-grafana-audit-restore-point-expiry.mjs` + `LERTIVAINT_GRAFANA_AUDIT_RESTORE_POINT_EXPIRY_NOTIFY`.
3. `bridge-branch-drift-incidentio-timeline-note.mjs` + `LERTIVAINT_BRANCH_DRIFT_INCIDENTIO_TIMELINE_NOTE`.

## Sonraki

Vulkan present fence recycle batch; audit glacier archive notify; drift Zenduty on-call override.

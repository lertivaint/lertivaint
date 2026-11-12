# ADR-084: Faz 43 — Present mode FIFO, audit MFA delete, drift Zenduty

## Durum

Kabul — spike.

## Karar

1. `LERTIVAINT_VULKAN_PRESENT_MODE_FIFO=1` → FIFO present mode spike (`vulkan_present_mode_fifo_spike`, `stage_osr_gpu_vk_present_mode_fifo_view`).
2. `apply-grafana-audit-mfa-delete-lock.mjs` + `LERTIVAINT_GRAFANA_AUDIT_MFA_DELETE_LOCK` for object-lock MFA delete governance.
3. `bridge-branch-drift-zenduty.mjs` + `ZENDUTY_INTEGRATION_KEY` in `branch-protection-sync`.

## Sonraki

Vulkan present wait idle; audit replication lock; drift Splunk HEC webhook.

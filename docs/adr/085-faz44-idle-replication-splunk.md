# ADR-085: Faz 44 — Present wait idle, audit replication, drift Splunk HEC

## Durum

Kabul — spike.

## Karar

1. `LERTIVAINT_VULKAN_PRESENT_WAIT_IDLE=1` → `vkDeviceWaitIdle` drain spike (`vulkan_present_wait_idle_spike`, `stage_osr_gpu_vk_present_wait_idle_view`).
2. `apply-grafana-audit-replication-lock.mjs` + `LERTIVAINT_GRAFANA_AUDIT_REPLICATION_LOCK` for cross-region audit replication.
3. `bridge-branch-drift-splunk-hec.mjs` + `SPLUNK_HEC_URL` / `SPLUNK_HEC_TOKEN` in `branch-protection-sync`.

## Sonraki

Vulkan present fence recycle; audit inventory manifest; drift Datadog events.

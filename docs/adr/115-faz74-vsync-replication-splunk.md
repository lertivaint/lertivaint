# ADR-115: Faz 74 — Vsync arm, replication lag stale notify, drift Splunk saved search tag sync

## Durum

Kabul — spike.

## Karar

1. `LERTIVAINT_VULKAN_PRESENT_VSYNC_ARM=1` → vsync arm spike (`vulkan_present_vsync_arm_spike`, `stage_osr_gpu_vk_present_vsync_arm_view`).
2. `notify-grafana-audit-replication-lag-stale.mjs` + `LERTIVAINT_GRAFANA_AUDIT_REPLICATION_LAG_STALE_NOTIFY`.
3. `bridge-branch-drift-splunk-saved-search-tag-sync.mjs` + `LERTIVAINT_BRANCH_DRIFT_SPLUNK_SAVED_SEARCH_TAG_SYNC`.

## Sonraki

Vulkan present swapchain retire handshake; audit inventory delivery stale notify; drift Datadog monitor tag sync.

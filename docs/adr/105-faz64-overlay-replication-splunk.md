# ADR-105: Faz 64 — Overlay blend, replication lag notify, drift Splunk saved search

## Durum

Kabul — spike.

## Karar

1. `LERTIVAINT_VULKAN_PRESENT_OVERLAY_BLEND=1` → overlay blend spike (`vulkan_present_overlay_blend_spike`, `stage_osr_gpu_vk_present_overlay_blend_view`).
2. `notify-grafana-audit-replication-lag.mjs` + `LERTIVAINT_GRAFANA_AUDIT_REPLICATION_LAG_NOTIFY`.
3. `bridge-branch-drift-splunk-saved-search.mjs` + `LERTIVAINT_BRANCH_DRIFT_SPLUNK_SAVED_SEARCH`.

## Sonraki

Vulkan present damage region clip; audit inventory stale notify; drift Datadog monitor mute.

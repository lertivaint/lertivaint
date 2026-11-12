# ADR-125: Faz 84 — Present queue device relink fence, ship completion stale notify, drift Dynatrace event tag sync

## Durum

Kabul — spike.

## Karar

1. `LERTIVAINT_VULKAN_PRESENT_QUEUE_DEVICE_RELINK_FENCE=1` → present queue device relink fence spike (`vulkan_present_queue_device_relink_fence_spike`, `stage_osr_gpu_vk_present_queue_device_relink_fence_view`).
2. `notify-grafana-audit-ship-completion-stale.mjs` + `LERTIVAINT_GRAFANA_AUDIT_SHIP_COMPLETION_STALE_NOTIFY` (Faz 84 verify bundle).
3. `bridge-branch-drift-dynatrace-event-tag-sync.mjs` + `LERTIVAINT_BRANCH_DRIFT_DYNATRACE_EVENT_TAG_SYNC`.

## Sonraki

Vulkan present queue submit relink handshake; audit replication lag stale notify; drift Splunk saved search tag sync.

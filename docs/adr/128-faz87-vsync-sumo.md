# ADR-128: Faz 87 — Present queue vsync rearm latch, access log gap stale notify, Sumo Logic event tag sync

## Durum

Kabul — spike.

## Karar

1. `LERTIVAINT_VULKAN_PRESENT_QUEUE_VSYNC_REARM_LATCH=1` → present queue vsync rearm latch spike (`vulkan_present_queue_vsync_rearm_latch_spike`, `stage_osr_gpu_vk_present_queue_vsync_rearm_latch_view`).
2. `notify-grafana-audit-access-log-gap-stale.mjs` + `LERTIVAINT_GRAFANA_AUDIT_ACCESS_LOG_GAP_STALE_NOTIFY` (Faz 87 verify bundle).
3. `bridge-branch-drift-sumo-logic-event-tag-sync.mjs` + `LERTIVAINT_BRANCH_DRIFT_SUMO_LOGIC_EVENT_TAG_SYNC`.

## Sonraki

Vulkan present queue swapchain tick align; audit event notify stale; drift xMatters note tag sync.

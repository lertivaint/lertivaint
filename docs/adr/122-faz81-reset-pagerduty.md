# ADR-122: Faz 81 — Present queue reset barrier, checksum manifest stale notify, drift PagerDuty schedule tag sync

## Durum

Kabul — spike.

## Karar

1. `LERTIVAINT_VULKAN_PRESENT_QUEUE_RESET_BARRIER=1` → present queue reset barrier spike (`vulkan_present_queue_reset_barrier_spike`, `stage_osr_gpu_vk_present_queue_reset_barrier_view`).
2. `notify-grafana-audit-checksum-manifest-stale.mjs` + `LERTIVAINT_GRAFANA_AUDIT_CHECKSUM_MANIFEST_STALE_NOTIFY` (Faz 81 verify bundle).
3. `bridge-branch-drift-pagerduty-schedule-tag-sync.mjs` + `LERTIVAINT_BRANCH_DRIFT_PAGERDUTY_SCHEDULE_TAG_SYNC`.

## Sonraki

Vulkan present queue reinit handshake; audit inventory delivery stale notify; drift VictorOps timeline tag sync.

# ADR-139: Faz 98 — Present queue drain stretch, restore point expiry stale notify, New Relic event tag sync

## Durum

Kabul — spike.

## Karar

1. `LERTIVAINT_VULKAN_PRESENT_QUEUE_DRAIN_STRETCH=1` → present queue drain stretch spike (`vulkan_present_queue_drain_stretch_spike`, `stage_osr_gpu_vk_present_queue_drain_stretch_view`).
2. `notify-grafana-audit-restore-point-expiry-stale.mjs` + `LERTIVAINT_GRAFANA_AUDIT_RESTORE_POINT_EXPIRY_STALE_NOTIFY` (Faz 98).
3. `bridge-branch-drift-newrelic-event-tag-sync.mjs` + `LERTIVAINT_BRANCH_DRIFT_NEWRELIC_EVENT_TAG_SYNC`.

## Sonraki

Vulkan present queue warmup stretch; audit presign get stale notify; drift Opsgenie escalation tag sync.

# ADR-137: Faz 96 — Present queue present idle stretch, glacier archive stale notify, Dynatrace event tag sync

## Durum

Kabul — spike.

## Karar

1. `LERTIVAINT_VULKAN_PRESENT_QUEUE_PRESENT_IDLE_STRETCH=1` → present queue present idle stretch spike (`vulkan_present_queue_present_idle_stretch_spike`, `stage_osr_gpu_vk_present_queue_present_idle_stretch_view`).
2. `notify-grafana-audit-glacier-archive-stale.mjs` + `LERTIVAINT_GRAFANA_AUDIT_GLACIER_ARCHIVE_STALE_NOTIFY` (Faz 96 verify bundle).
3. `bridge-branch-drift-dynatrace-event-tag-sync.mjs` + `LERTIVAINT_BRANCH_DRIFT_DYNATRACE_EVENT_TAG_SYNC` (Faz 96 verify bundle).

## Sonraki

Vulkan present queue flush stretch; audit glacier restore stale notify; drift Splunk index tag sync.

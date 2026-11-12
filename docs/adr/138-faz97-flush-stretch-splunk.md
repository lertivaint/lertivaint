# ADR-138: Faz 97 — Present queue flush stretch, glacier restore stale notify, Splunk index tag sync

## Durum

Kabul — spike.

## Karar

1. `LERTIVAINT_VULKAN_PRESENT_QUEUE_FLUSH_STRETCH=1` → present queue flush stretch spike (`vulkan_present_queue_flush_stretch_spike`, `stage_osr_gpu_vk_present_queue_flush_stretch_view`).
2. `notify-grafana-audit-glacier-restore-stale.mjs` + `LERTIVAINT_GRAFANA_AUDIT_GLACIER_RESTORE_STALE_NOTIFY` (Faz 97).
3. `bridge-branch-drift-splunk-index-tag-sync.mjs` + `LERTIVAINT_BRANCH_DRIFT_SPLUNK_INDEX_TAG_SYNC`.

## Sonraki

Vulkan present queue drain stretch; audit restore point expiry stale notify; drift New Relic event tag sync.

# ADR-126: Faz 85 — Present queue submit relink handshake, replication lag stale notify, Splunk saved search tag sync

## Durum

Kabul — spike.

## Karar

1. `LERTIVAINT_VULKAN_PRESENT_QUEUE_SUBMIT_RELINK_HANDSHAKE=1` → present queue submit relink handshake spike (`vulkan_present_queue_submit_relink_handshake_spike`, `stage_osr_gpu_vk_present_queue_submit_relink_handshake_view`).
2. `notify-grafana-audit-replication-lag-stale.mjs` + `LERTIVAINT_GRAFANA_AUDIT_REPLICATION_LAG_STALE_NOTIFY` (Faz 85 verify bundle).
3. `bridge-branch-drift-splunk-saved-search-tag-sync.mjs` + `LERTIVAINT_BRANCH_DRIFT_SPLUNK_SAVED_SEARCH_TAG_SYNC`.

## Sonraki

Vulkan present queue present resubmit gate; audit inventory delivery stale notify; drift Datadog monitor tag sync.

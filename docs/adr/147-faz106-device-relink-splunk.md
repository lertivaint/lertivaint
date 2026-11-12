# ADR-147: Faz 106 — Present queue device relink stretch, inventory delivery stale notify, Splunk saved search tag sync

## Durum

Kabul — spike.

## Karar

1. `LERTIVAINT_VULKAN_PRESENT_QUEUE_DEVICE_RELINK_STRETCH=1` → present queue device relink stretch spike (`vulkan_present_queue_device_relink_stretch_spike`, `stage_osr_gpu_vk_present_queue_device_relink_stretch_view`).
2. `notify-grafana-audit-inventory-delivery-stale.mjs` + `LERTIVAINT_GRAFANA_AUDIT_INVENTORY_DELIVERY_STALE_NOTIFY` (Faz 106 verify bundle).
3. `bridge-branch-drift-splunk-saved-search-tag-sync.mjs` + `LERTIVAINT_BRANCH_DRIFT_SPLUNK_SAVED_SEARCH_TAG_SYNC` (Faz 106 verify bundle).

## Sonraki

Vulkan present queue warm resume stretch; audit inventory stale notify; drift Sumo Logic event tag sync.

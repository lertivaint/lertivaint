# ADR-127: Faz 86 — Present queue present resubmit gate, inventory delivery stale notify, Datadog monitor tag sync

## Durum

Kabul — spike.

## Karar

1. `LERTIVAINT_VULKAN_PRESENT_QUEUE_PRESENT_RESUBMIT_GATE=1` → present queue present resubmit gate spike (`vulkan_present_queue_present_resubmit_gate_spike`, `stage_osr_gpu_vk_present_queue_present_resubmit_gate_view`).
2. `notify-grafana-audit-inventory-delivery-stale.mjs` + `LERTIVAINT_GRAFANA_AUDIT_INVENTORY_DELIVERY_STALE_NOTIFY` (Faz 86 verify bundle).
3. `bridge-branch-drift-datadog-monitor-tag-sync.mjs` + `LERTIVAINT_BRANCH_DRIFT_DATADOG_MONITOR_TAG_SYNC`.

## Sonraki

Vulkan present queue vsync rearm latch; audit access log gap stale notify; drift Sumo Logic event tag sync.

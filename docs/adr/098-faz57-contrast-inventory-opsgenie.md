# ADR-098: Faz 57 — Contrast reserve, inventory delivery notify, drift Opsgenie escalation

## Durum

Kabul — spike.

## Karar

1. `LERTIVAINT_VULKAN_PRESENT_CONTRAST_RESERVE=1` → HDR contrast headroom spike (`vulkan_present_contrast_reserve_spike`, `stage_osr_gpu_vk_present_contrast_reserve_view`).
2. `notify-grafana-audit-inventory-delivery.mjs` + `LERTIVAINT_GRAFANA_AUDIT_INVENTORY_DELIVERY_NOTIFY`.
3. `bridge-branch-drift-opsgenie-escalation.mjs` + `LERTIVAINT_BRANCH_DRIFT_OPSGENIE_ESCALATION`.

## Sonraki

Vulkan present perceptual quantizer; audit legal-hold release notify; drift New Relic issue route.

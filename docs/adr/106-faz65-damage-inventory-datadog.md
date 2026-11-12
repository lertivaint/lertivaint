# ADR-106: Faz 65 — Damage region clip, inventory stale notify, drift Datadog monitor mute

## Durum

Kabul — spike.

## Karar

1. `LERTIVAINT_VULKAN_PRESENT_DAMAGE_REGION_CLIP=1` → damage region clip spike (`vulkan_present_damage_region_clip_spike`, `stage_osr_gpu_vk_present_damage_region_clip_view`).
2. `notify-grafana-audit-inventory-stale.mjs` + `LERTIVAINT_GRAFANA_AUDIT_INVENTORY_STALE_NOTIFY`.
3. `bridge-branch-drift-datadog-monitor-mute.mjs` + `LERTIVAINT_BRANCH_DRIFT_DATADOG_MONITOR_MUTE`.

## Sonraki

Vulkan present HDR static metadata block; audit legal-hold pending notify; drift New Relic deployment marker.

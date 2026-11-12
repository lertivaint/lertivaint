# ADR-086: Faz 45 — Present fence recycle, audit inventory, drift Datadog

## Durum

Kabul — spike.

## Karar

1. `LERTIVAINT_VULKAN_PRESENT_FENCE_RECYCLE=1` → fence pool recycle spike (`vulkan_present_fence_recycle_spike`, `stage_osr_gpu_vk_present_fence_recycle_view`).
2. `manifest-grafana-audit-inventory.mjs` + `LERTIVAINT_GRAFANA_AUDIT_INVENTORY_MANIFEST` for compliance object listing.
3. `bridge-branch-drift-datadog-events.mjs` + `DATADOG_API_KEY` in `branch-protection-sync`.

## Sonraki

Vulkan present semaphore pool; audit restore point; drift New Relic events.

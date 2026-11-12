# ADR-136: Faz 95 — Present queue swapchain recycle defer, inventory stale notify, Azure DevOps work item label tag sync

## Durum

Kabul — spike.

## Karar

1. `LERTIVAINT_VULKAN_PRESENT_QUEUE_SWAPCHAIN_RECYCLE_DEFER=1` → present queue swapchain recycle defer spike (`vulkan_present_queue_swapchain_recycle_defer_spike`, `stage_osr_gpu_vk_present_queue_swapchain_recycle_defer_view`).
2. `notify-grafana-audit-inventory-stale.mjs` + `LERTIVAINT_GRAFANA_AUDIT_INVENTORY_STALE_NOTIFY` (Faz 95 verify bundle).
3. `bridge-branch-drift-azure-devops-work-item-label-tag-sync.mjs` + `LERTIVAINT_BRANCH_DRIFT_AZURE_DEVOPS_WORK_ITEM_LABEL_TAG_SYNC`.

## Sonraki

Vulkan present queue present idle stretch; audit glacier archive stale notify; drift Dynatrace event tag sync.

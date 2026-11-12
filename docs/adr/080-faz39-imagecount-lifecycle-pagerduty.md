# ADR-080: Faz 39 — Swapchain image count, audit lifecycle tag, drift PagerDuty

## Durum

Kabul — spike.

## Karar

1. `LERTIVAINT_VULKAN_SWAPCHAIN_IMAGE_COUNT=1` → image count spike (`vulkan_swapchain_image_count_spike`, `stage_osr_gpu_vk_swapchain_image_count_view`).
2. `tag-grafana-audit-lifecycle.mjs` + `LERTIVAINT_GRAFANA_AUDIT_LIFECYCLE_TAG` for compliance object tags.
3. `route-branch-drift-pagerduty.mjs` + Events API v2 example in `branch-protection-sync`.

## Sonraki

Vulkan swapchain recreate; audit object versioning; drift Opsgenie bridge.

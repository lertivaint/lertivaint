# ADR-079: Faz 38 — Swapchain extent, audit GET presign, drift Slack webhook

## Durum

Kabul — spike.

## Karar

1. `LERTIVAINT_VULKAN_SWAPCHAIN_EXTENT=1` → swapchain extent spike (`vulkan_swapchain_extent_spike`, `stage_osr_gpu_vk_swapchain_extent_view`).
2. `presign-get-grafana-audit.mjs` + `LERTIVAINT_GRAFANA_AUDIT_PRESIGN_GET` for presigned audit object GET.
3. `notify-branch-drift-slack.mjs` + webhook example in `branch-protection-sync` dry-run path.

## Sonraki

Vulkan swapchain image count; audit object lifecycle tag; drift PagerDuty route.

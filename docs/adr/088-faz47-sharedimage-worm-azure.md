# ADR-088: Faz 47 — Present shared image, audit WORM, drift Azure Monitor

## Durum

Kabul — spike.

## Karar

1. `LERTIVAINT_VULKAN_PRESENT_SHARED_IMAGE=1` → `VK_KHR_shared_presentable_image` spike (`vulkan_present_shared_image_spike`, `stage_osr_gpu_vk_present_shared_image_view`).
2. `apply-grafana-audit-worm-lock.mjs` + `LERTIVAINT_GRAFANA_AUDIT_WORM_LOCK` for COMPLIANCE object-lock WORM.
3. `bridge-branch-drift-azure-monitor.mjs` + `AZURE_MONITOR_WEBHOOK_URL` in `branch-protection-sync`.

## Sonraki

Vulkan present compositor layer; audit bucket policy lock; drift Dynatrace events.

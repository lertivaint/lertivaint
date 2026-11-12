# ADR-081: Faz 40 — Swapchain recreate, audit versioning, drift Opsgenie

## Durum

Kabul — spike.

## Karar

1. `LERTIVAINT_VULKAN_SWAPCHAIN_RECREATE=1` → OUT_OF_DATE recreate spike (`vulkan_swapchain_recreate_spike`, `stage_osr_gpu_vk_swapchain_recreate_view`).
2. `version-grafana-audit-object.mjs` + `LERTIVAINT_GRAFANA_AUDIT_OBJECT_VERSION` for versioned audit objects.
3. `bridge-branch-drift-opsgenie.mjs` + Opsgenie example in `branch-protection-sync`.

## Sonraki

Vulkan present region; audit glacier transition; drift Statuspage component.

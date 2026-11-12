# ADR-082: Faz 41 — Present region, audit glacier, drift Statuspage

## Durum

Kabul — spike.

## Karar

1. `LERTIVAINT_VULKAN_PRESENT_REGION=1` → damage region present spike (`vulkan_present_region_spike`, `stage_osr_gpu_vk_present_region_view`).
2. `transition-grafana-audit-glacier.mjs` + `LERTIVAINT_GRAFANA_AUDIT_GLACIER_TRANSITION` for lifecycle deep-archive path.
3. `update-branch-drift-statuspage.mjs` + Statuspage example in `branch-protection-sync`.

## Sonraki

Vulkan present timing; audit legal hold; drift incident.io webhook.

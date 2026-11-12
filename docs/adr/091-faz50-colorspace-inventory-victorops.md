# ADR-091: Faz 50 — Color space, audit inventory verify, drift VictorOps

## Durum

Kabul — spike.

## Karar

1. `LERTIVAINT_VULKAN_PRESENT_COLOR_SPACE=1` → display color space spike (`vulkan_present_color_space_spike`, `stage_osr_gpu_vk_present_color_space_view`).
2. `run-grafana-audit-inventory-verify.mjs` + `LERTIVAINT_GRAFANA_AUDIT_INVENTORY_VERIFY` cross-checks manifest keys.
3. `bridge-branch-drift-victorops.mjs` + `VICTOROPS_ROUTING_KEY` in `branch-protection-sync`.

## Sonraki

Vulkan present gamma ramp; audit access log ship; drift xMatters route.

# ADR-092: Faz 51 — Gamma ramp, audit access log ship, drift xMatters

## Durum

Kabul — spike.

## Karar

1. `LERTIVAINT_VULKAN_PRESENT_GAMMA_RAMP=1` → gamma ramp spike (`vulkan_present_gamma_ramp_spike`, `stage_osr_gpu_vk_present_gamma_ramp_view`).
2. `ship-grafana-audit-access-log.mjs` + `LERTIVAINT_GRAFANA_AUDIT_ACCESS_LOG_SHIP` for compliance access log bundle.
3. `bridge-branch-drift-xmatters.mjs` + `XMATTERS_API_KEY` / `XMATTERS_BASE_URL` in `branch-protection-sync`.

## Sonraki

Vulkan present EOTF curve; audit multipart upload; drift ServiceNow webhook.

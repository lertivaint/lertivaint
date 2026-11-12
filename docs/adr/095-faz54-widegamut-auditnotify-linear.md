# ADR-095: Faz 54 — Wide-gamut matrix, audit event notify, drift Linear

## Durum

Kabul — spike.

## Karar

1. `LERTIVAINT_VULKAN_PRESENT_WIDE_GAMUT_MATRIX=1` → BT.2020 matrix spike (`vulkan_present_wide_gamut_matrix_spike`, `stage_osr_gpu_vk_present_wide_gamut_matrix_view`).
2. `notify-grafana-audit-event.mjs` + `LERTIVAINT_GRAFANA_AUDIT_EVENT_NOTIFY` for SNS-style audit change events.
3. `bridge-branch-drift-linear.mjs` + `LINEAR_WEBHOOK_URL` / `LINEAR_API_KEY` in `branch-protection-sync`.

## Sonraki

Vulkan present chromatic adaptation; audit Glacier restore notify; drift GitLab issue route.

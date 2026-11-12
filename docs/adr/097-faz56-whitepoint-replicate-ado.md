# ADR-097: Faz 56 — White-point trim, replicate notify, drift Azure DevOps

## Durum

Kabul — spike.

## Karar

1. `LERTIVAINT_VULKAN_PRESENT_WHITE_POINT_TRIM=1` → D50/D65 trim spike (`vulkan_present_white_point_trim_spike`, `stage_osr_gpu_vk_present_white_point_trim_view`).
2. `notify-grafana-audit-replicate.mjs` + `LERTIVAINT_GRAFANA_AUDIT_REPLICATE_NOTIFY` for cross-region replication complete.
3. `bridge-branch-drift-azure-devops.mjs` + `AZURE_DEVOPS_*` in `branch-protection-sync`.

## Sonraki

Vulkan present contrast reserve; audit inventory delivery notify; drift Opsgenie escalation.

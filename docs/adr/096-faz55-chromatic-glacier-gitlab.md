# ADR-096: Faz 55 — Chromatic adaptation, Glacier restore notify, drift GitLab

## Durum

Kabul — spike.

## Karar

1. `LERTIVAINT_VULKAN_PRESENT_CHROMATIC_ADAPTATION=1` → Bradford CAT spike (`vulkan_present_chromatic_adaptation_spike`, `stage_osr_gpu_vk_present_chromatic_adaptation_view`).
2. `notify-grafana-audit-glacier-restore.mjs` + `LERTIVAINT_GRAFANA_AUDIT_GLACIER_RESTORE_NOTIFY` for restore-complete webhook.
3. `bridge-branch-drift-gitlab.mjs` + `GITLAB_API_TOKEN` / `GITLAB_PROJECT_ID` in `branch-protection-sync`.

## Sonraki

Vulkan present white-point trim; audit cross-region replicate notify; drift Azure DevOps work item.

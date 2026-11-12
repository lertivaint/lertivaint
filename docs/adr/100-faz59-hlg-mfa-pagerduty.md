# ADR-100: Faz 59 — HLG OOTF, MFA delete complete notify, drift PagerDuty schedule

## Durum

Kabul — spike.

## Karar

1. `LERTIVAINT_VULKAN_PRESENT_HLG_OOTF=1` → BT.2100 HLG OOTF spike (`vulkan_present_hlg_ootf_spike`, `stage_osr_gpu_vk_present_hlg_ootf_view`).
2. `notify-grafana-audit-mfa-delete-complete.mjs` + `LERTIVAINT_GRAFANA_AUDIT_MFA_DELETE_COMPLETE_NOTIFY`.
3. `bridge-branch-drift-pagerduty-schedule.mjs` + `LERTIVAINT_BRANCH_DRIFT_PAGERDUTY_SCHEDULE_OVERRIDE`.

## Sonraki

Vulkan present SDR fallback curve; audit worm lock completion notify; drift Statuspage component update.

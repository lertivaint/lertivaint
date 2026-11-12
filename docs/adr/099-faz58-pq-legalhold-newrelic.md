# ADR-099: Faz 58 — Perceptual quantizer, legal-hold release notify, drift New Relic issue

## Durum

Kabul — spike.

## Karar

1. `LERTIVAINT_VULKAN_PRESENT_PERCEPTUAL_QUANTIZER=1` → ST.2084 PQ spike (`vulkan_present_perceptual_quantizer_spike`, `stage_osr_gpu_vk_present_perceptual_quantizer_view`).
2. `notify-grafana-audit-legal-hold-release.mjs` + `LERTIVAINT_GRAFANA_AUDIT_LEGAL_HOLD_RELEASE_NOTIFY`.
3. `bridge-branch-drift-newrelic-issue.mjs` + `LERTIVAINT_BRANCH_DRIFT_NEWRELIC_ISSUE`.

## Sonraki

Vulkan present HLG OOTF; audit MFA delete completion notify; drift PagerDuty schedule override.

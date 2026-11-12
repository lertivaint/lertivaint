# ADR-101: Faz 60 — SDR fallback curve, WORM lock notify, drift Statuspage component

## Durum

Kabul — spike.

## Karar

1. `LERTIVAINT_VULKAN_PRESENT_SDR_FALLBACK_CURVE=1` → SDR fallback gamma spike (`vulkan_present_sdr_fallback_curve_spike`, `stage_osr_gpu_vk_present_sdr_fallback_curve_view`).
2. `notify-grafana-audit-worm-lock-complete.mjs` + `LERTIVAINT_GRAFANA_AUDIT_WORM_LOCK_COMPLETE_NOTIFY`.
3. `bridge-branch-drift-statuspage-component.mjs` + `LERTIVAINT_BRANCH_DRIFT_STATUSPAGE_COMPONENT`.

## Sonraki

Vulkan present display mapping LUT; audit checksum manifest notify; drift VictorOps timeline.

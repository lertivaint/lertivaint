# ADR-102: Faz 61 — Display mapping LUT, checksum manifest notify, drift VictorOps timeline

## Durum

Kabul — spike.

## Karar

1. `LERTIVAINT_VULKAN_PRESENT_DISPLAY_MAPPING_LUT=1` → 3D LUT spike (`vulkan_present_display_mapping_lut_spike`, `stage_osr_gpu_vk_present_display_mapping_lut_view`).
2. `notify-grafana-audit-checksum-manifest.mjs` + `LERTIVAINT_GRAFANA_AUDIT_CHECKSUM_MANIFEST_NOTIFY`.
3. `bridge-branch-drift-victorops-timeline.mjs` + `LERTIVAINT_BRANCH_DRIFT_VICTOROPS_TIMELINE`.

## Sonraki

Vulkan present metadata embed tag; audit presign GET expiry notify; drift xMatters bridge note.

# ADR-094: Faz 53 — Tonemap LUT, audit checksum manifest, drift Jira

## Durum

Kabul — spike.

## Karar

1. `LERTIVAINT_VULKAN_PRESENT_TONEMAP_LUT=1` → 3D LUT tonemap spike (`vulkan_present_tonemap_lut_spike`, `stage_osr_gpu_vk_present_tonemap_lut_view`).
2. `manifest-grafana-audit-checksum.mjs` + `LERTIVAINT_GRAFANA_AUDIT_CHECKSUM_MANIFEST` for SHA-256 compliance checksum manifest.
3. `bridge-branch-drift-jira.mjs` + `JIRA_BASE_URL` / `JIRA_API_TOKEN` in `branch-protection-sync`.

## Sonraki

Vulkan present wide-gamut matrix; audit event notification; drift Linear webhook.

# ADR-093: Faz 52 — EOTF curve, audit multipart upload, drift ServiceNow

## Durum

Kabul — spike.

## Karar

1. `LERTIVAINT_VULKAN_PRESENT_EOTF_CURVE=1` → ST2084 EOTF spike (`vulkan_present_eotf_curve_spike`, `stage_osr_gpu_vk_present_eotf_curve_view`).
2. `upload-grafana-audit-multipart.mjs` + `LERTIVAINT_GRAFANA_AUDIT_MULTIPART_UPLOAD` for S3 multipart compliance uploads.
3. `bridge-branch-drift-servicenow.mjs` + `SERVICENOW_INSTANCE_URL` / `SERVICENOW_WEBHOOK_SECRET` in `branch-protection-sync`.

## Sonraki

Vulkan present tonemap LUT; audit checksum manifest; drift Jira issue route.

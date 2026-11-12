# ADR-090: Faz 49 — HDR metadata, audit encryption default, drift Sumo Logic

## Durum

Kabul — spike.

## Karar

1. `LERTIVAINT_VULKAN_PRESENT_HDR_METADATA=1` → HDR mastering spike (`vulkan_present_hdr_metadata_spike`, `stage_osr_gpu_vk_present_hdr_metadata_view`).
2. `apply-grafana-audit-encryption-default.mjs` + `LERTIVAINT_GRAFANA_AUDIT_ENCRYPTION_DEFAULT` for SSE-KMS default on audit prefix uploads.
3. `bridge-branch-drift-sumo-logic.mjs` + `SUMO_LOGIC_HTTP_COLLECTOR_URL` in `branch-protection-sync`.

## Sonraki

Vulkan present color space; audit inventory verify; drift VictorOps route.

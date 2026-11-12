# ADR-107: Faz 66 — HDR static metadata, legal-hold pending notify, drift New Relic deployment marker

## Durum

Kabul — spike.

## Karar

1. `LERTIVAINT_VULKAN_PRESENT_HDR_STATIC_METADATA_BLOCK=1` → static HDR metadata spike (`vulkan_present_hdr_static_metadata_block_spike`, `stage_osr_gpu_vk_present_hdr_static_metadata_block_view`).
2. `notify-grafana-audit-legal-hold-pending.mjs` + `LERTIVAINT_GRAFANA_AUDIT_LEGAL_HOLD_PENDING_NOTIFY`.
3. `bridge-branch-drift-newrelic-deployment-marker.mjs` + `LERTIVAINT_BRANCH_DRIFT_NEWRELIC_DEPLOYMENT_MARKER`.

## Sonraki

Vulkan present wait idle barrier; audit restore point expiry notify; drift Incident.io timeline note.

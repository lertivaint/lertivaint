# ADR-103: Faz 62 — Metadata embed tag, presign expiry notify, drift xMatters note

## Durum

Kabul — spike.

## Karar

1. `LERTIVAINT_VULKAN_PRESENT_METADATA_EMBED_TAG=1` → SEI metadata tag spike (`vulkan_present_metadata_embed_tag_spike`, `stage_osr_gpu_vk_present_metadata_embed_tag_view`).
2. `notify-grafana-audit-presign-expiry.mjs` + `LERTIVAINT_GRAFANA_AUDIT_PRESIGN_EXPIRY_NOTIFY`.
3. `bridge-branch-drift-xmatters-note.mjs` + `LERTIVAINT_BRANCH_DRIFT_XMATTERS_BRIDGE_NOTE`.

## Sonraki

Vulkan present frame stamp hash; audit ship completion notify; drift ServiceNow catalog task.

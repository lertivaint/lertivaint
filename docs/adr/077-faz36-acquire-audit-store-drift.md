# ADR-077: Faz 36 — AcquireNextImage, audit object store, branch drift

## Durum

Kabul — spike.

## Karar

1. `LERTIVAINT_VULKAN_ACQUIRE_NEXT_IMAGE=1` → surface acquire spike (`vulkan_acquire_next_image_spike`, `stage_osr_gpu_vk_acquire_next_image_view`).
2. `ship-grafana-apply-audit.mjs` + `LERTIVAINT_GRAFANA_AUDIT_OBJECT_STORE` for compliance JSONL upload path.
3. `detect-branch-protection-drift.mjs` manifest vs `gh api` GET protection.

## Sonraki

Wsi platform surface on Tauri; audit SigV4 PUT; branch drift alert to Grafana.

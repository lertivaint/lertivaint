# ADR-109: Faz 68 — Fence recycle batch, glacier archive notify, drift Zenduty on-call override

## Durum

Kabul — spike.

## Karar

1. `LERTIVAINT_VULKAN_PRESENT_FENCE_RECYCLE_BATCH=1` → fence recycle batch spike (`vulkan_present_fence_recycle_batch_spike`, `stage_osr_gpu_vk_present_fence_recycle_batch_view`).
2. `notify-grafana-audit-glacier-archive.mjs` + `LERTIVAINT_GRAFANA_AUDIT_GLACIER_ARCHIVE_NOTIFY`.
3. `bridge-branch-drift-zenduty-oncall-override.mjs` + `LERTIVAINT_BRANCH_DRIFT_ZENDUTY_ONCALL_OVERRIDE`.

## Sonraki

Vulkan present semaphore pool warmup; audit worm lock pending notify; drift Linear label sync.

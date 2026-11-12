# ADR-087: Faz 46 — Present semaphore pool, audit restore, drift New Relic

## Durum

Kabul — spike.

## Karar

1. `LERTIVAINT_VULKAN_PRESENT_SEMAPHORE_POOL=1` → present/acquire semaphore ring spike (`vulkan_present_semaphore_pool_spike`, `stage_osr_gpu_vk_present_semaphore_pool_view`).
2. `apply-grafana-audit-restore-point.mjs` + `LERTIVAINT_GRAFANA_AUDIT_RESTORE_POINT` for PITR-style restore point manifest.
3. `bridge-branch-drift-newrelic-events.mjs` + `NEW_RELIC_INSERT_KEY` in `branch-protection-sync`.

## Sonraki

Vulkan present shared image; audit worm lock; drift Azure Monitor events.

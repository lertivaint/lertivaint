# ADR-076: Faz 35 — present sync, Grafana audit export, live branch `gh api`

## Durum

Kabul — spike.

## Karar

1. `LERTIVAINT_VULKAN_PRESENT_SYNC=1` → fence/semaphore present sync outcome (`vulkan_present_sync_spike`, `stage_osr_gpu_vk_present_sync_view`).
2. Grafana apply audit JSONL export (`export-grafana-apply-audit.mjs`, `LERTIVAINT_GRAFANA_APPLY_AUDIT_EXPORT` on live POST).
3. `apply-github-branch-protection.mjs` live `gh api PUT` when apply + PAT audit + `GITHUB_REPOSITORY` set; optional workflow dispatch.

## Sonraki

AcquireNextImageKHR real surface; Grafana audit ship to object store; branch protection drift detect.

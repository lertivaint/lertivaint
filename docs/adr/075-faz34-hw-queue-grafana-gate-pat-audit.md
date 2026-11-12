# ADR-075: Faz 34 — HW queue submit, Grafana org gate, PAT scope audit

## Durum

Kabul — spike.

## Karar

1. `LERTIVAINT_VULKAN_HW_QUEUE_SUBMIT=1` → present queue submit outcome after dispatch (`vulkan_hw_queue_submit_spike`, `stage_osr_gpu_vk_hw_queue_submit_view`).
2. `LERTIVAINT_GRAFANA_ORG_APPLY_GATE=1` required for live Grafana contact POST; manifest + workflow wiring.
3. `LERTIVAINT_GITHUB_PAT_SCOPE_AUDIT=1` gate for branch-protection live apply; `audit-github-pat-scope.mjs` dry-run.

## Sonraki

Fence/semaphore present sync; Grafana apply audit log export; branch protection `gh api` live PUT behind PAT.

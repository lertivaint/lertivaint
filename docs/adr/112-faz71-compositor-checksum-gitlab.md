# ADR-112: Faz 71 — Compositor layer submit, checksum manifest stale notify, drift GitLab MR label sync

## Durum

Kabul — spike.

## Karar

1. `LERTIVAINT_VULKAN_PRESENT_COMPOSITOR_LAYER_SUBMIT=1` → compositor layer submit spike (`vulkan_present_compositor_layer_submit_spike`, `stage_osr_gpu_vk_present_compositor_layer_submit_view`).
2. `notify-grafana-audit-checksum-manifest-stale.mjs` + `LERTIVAINT_GRAFANA_AUDIT_CHECKSUM_MANIFEST_STALE_NOTIFY`.
3. `bridge-branch-drift-gitlab-mr-label-sync.mjs` + `LERTIVAINT_BRANCH_DRIFT_GITLAB_MR_LABEL_SYNC`.

## Sonraki

Vulkan present frame latch signal; audit presign expiry stale notify; drift Azure DevOps work item label sync.

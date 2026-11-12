# ADR-437: Faz 396 — Present queue vsync rearm latch stretch, presign get stale notify, GitLab MR label tag sync

## Durum

Kabul — spike.

## Karar

1. `LERTIVAINT_VULKAN_PRESENT_QUEUE_VSYNC_REARM_LATCH_STRETCH=1` → present queue vsync rearm latch stretch spike (`vulkan_present_queue_vsync_rearm_latch_stretch_spike`, `stage_osr_gpu_vk_present_queue_vsync_rearm_latch_stretch_view`), gate yolundan gelen swapchain tick align stretch (Faz 395, tur 34) üstüne kablolu (tur 34 adım 7/8).
2. `notify-grafana-audit-presign-get-stale.mjs` + `LERTIVAINT_GRAFANA_AUDIT_PRESIGN_GET_STALE_NOTIFY` (Faz 396 verify bundle).
3. `bridge-branch-drift-gitlab-mr-label-tag-sync.mjs` + `LERTIVAINT_BRANCH_DRIFT_GITLAB_MR_LABEL_TAG_SYNC` (Faz 396 verify bundle).

## Sonraki

Vulkan present queue present resubmit gate stretch; audit multipart upload stale notify; drift Dynatrace deployment marker tag sync (tur 34 kapanış, Faz 397).

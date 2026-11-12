# ADR-490: Faz 436 — vsync rearm latch stretch, presign GET stale notify, GitLab MR label tag sync

## Durum

Kabul — spike (tur 59).

## Karar

Faz 436 verify bundle (Faz 428 kalıbı):

1. `LERTIVAINT_VULKAN_PRESENT_QUEUE_VSYNC_REARM_LATCH_STRETCH=1` — swapchain tick align (Faz 435) sonrası vsync rearm latch stretch + Tauri view.
2. `notify-grafana-audit-presign-get-stale.mjs` + bridge presign GET stale notify.
3. `bridge-branch-drift-gitlab-mr-label-tag-sync.mjs` + GitLab MR label tag sync.

## Doğrulama

```bash
node scripts/verify-faz436-vsync-rearm-gitlab.mjs
```

## Sonraki

**Faz 437** — present resubmit gate stretch; multipart upload stale; Dynatrace deployment marker tag sync (tur 60, ROADMAP).

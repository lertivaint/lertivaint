# ADR-506: Faz 452 — vsync rearm latch stretch, presign GET stale notify, GitLab MR label tag sync

## Durum

Kabul — spike (tur 75).

## Karar

Faz 452 verify bundle (Faz 444 kalıbı):

1. `LERTIVAINT_VULKAN_PRESENT_QUEUE_VSYNC_REARM_LATCH_STRETCH=1` — swapchain tick align stretch (Faz 451) sonrası vsync rearm latch stretch + Tauri view.
2. `notify-grafana-audit-presign-get-stale.mjs` + bridge presign GET stale notify.
3. `bridge-branch-drift-gitlab-mr-label-tag-sync.mjs` + GitLab MR label tag sync.

## Doğrulama

```bash
node scripts/verify-faz452-vsync-rearm-gitlab.mjs
```

## Sonraki

**Faz 453** — present resubmit gate stretch; multipart upload stale notify; Dynatrace deployment marker tag sync (tur 76, ROADMAP).

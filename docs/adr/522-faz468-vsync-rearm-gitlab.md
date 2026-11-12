# ADR-522: Faz 468 — vsync rearm latch stretch, presign GET stale notify, GitLab MR label tag sync

## Durum

Kabul — spike (tur 91).

## Karar

Faz 468 verify bundle (Faz 460 kalıbı):

1. `LERTIVAINT_VULKAN_PRESENT_QUEUE_VSYNC_REARM_LATCH_STRETCH=1` — swapchain tick align stretch (Faz 467) sonrası vsync rearm latch stretch + Tauri view.
2. `notify-grafana-audit-presign-get-stale.mjs` + bridge presign GET stale notify.
3. `bridge-branch-drift-gitlab-mr-label-tag-sync.mjs` + GitLab MR label tag sync.

## Doğrulama

```bash
node scripts/verify-faz468-vsync-rearm-gitlab.mjs
```

## Sonraki

**Faz 469** tamamlandı — ADR-523.

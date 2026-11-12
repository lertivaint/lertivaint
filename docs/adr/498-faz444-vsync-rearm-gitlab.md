# ADR-498: Faz 444 — vsync rearm latch stretch, presign GET stale notify, GitLab MR label tag sync

## Durum

Kabul — spike (tur 67).

## Karar

Faz 444 verify bundle (Faz 436 kalıbı):

1. `LERTIVAINT_VULKAN_PRESENT_QUEUE_VSYNC_REARM_LATCH_STRETCH=1` — swapchain tick align (Faz 443) sonrası vsync rearm latch stretch + Tauri view.
2. `notify-grafana-audit-presign-get-stale.mjs` + bridge presign GET stale notify.
3. `bridge-branch-drift-gitlab-mr-label-tag-sync.mjs` + GitLab MR label tag sync.

## Doğrulama

```bash
node scripts/verify-faz444-vsync-rearm-gitlab.mjs
```

## Sonraki

**Faz 445** — present resubmit gate stretch; multipart upload stale; Dynatrace deployment marker tag sync (tur 68, ROADMAP).

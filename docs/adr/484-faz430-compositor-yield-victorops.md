# ADR-484: Faz 430 — compositor yield stretch, checksum manifest stale, VictorOps timeline tag sync

## Durum

Kabul — spike (tur 53).

## Karar

Faz 430 verify bundle (Faz 422 kalıbı):

1. `LERTIVAINT_VULKAN_PRESENT_QUEUE_COMPOSITOR_YIELD_STRETCH=1` — present resubmit gate (Faz 429) sonrası compositor yield stretch + Tauri view.
2. `notify-grafana-audit-checksum-manifest-stale.mjs` + bridge checksum manifest stale notify.
3. `bridge-branch-drift-victorops-timeline-tag-sync.mjs` + VictorOps timeline tag sync.

## Doğrulama

```bash
node scripts/verify-faz430-compositor-yield-victorops.mjs
```

## Sonraki

**Faz 431** — submit throttle stretch; access-log gap stale notify; PagerDuty schedule tag sync (tur 54, ROADMAP).

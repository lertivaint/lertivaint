# ADR-471: Faz 417 — display phase lock stretch, event notify stale, Datadog monitor tag sync

## Durum

Kabul — spike (tur 40).

## Karar

Faz 417 verify bundle (Faz 409 + Faz 408 notify kalıbı):

1. `LERTIVAINT_VULKAN_PRESENT_QUEUE_DISPLAY_PHASE_LOCK_STRETCH=1` — refresh cadence stretch (Faz 416) sonrası display phase lock stretch spike + Tauri view.
2. `notify-grafana-audit-event-notify-stale.mjs` + bridge event notify stale.
3. `bridge-branch-drift-datadog-monitor-tag-sync.mjs` + Datadog monitor tag sync.

## Doğrulama

```bash
node scripts/verify-faz417-display-phase-datadog.mjs
```

## Sonraki

**Faz 418** — frame pacing latch stretch; inventory stale notify; Sumo Logic event tag sync (tur 41, ROADMAP).

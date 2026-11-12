# ADR-119: Faz 78 — Present queue idle signal, event notify stale, drift xMatters note tag sync

## Durum

Kabul — spike.

## Karar

1. `LERTIVAINT_VULKAN_PRESENT_QUEUE_IDLE_SIGNAL=1` → present queue idle signal spike (`vulkan_present_queue_idle_signal_spike`, `stage_osr_gpu_vk_present_queue_idle_signal_view`).
2. `notify-grafana-audit-event-notify-stale.mjs` + `LERTIVAINT_GRAFANA_AUDIT_EVENT_NOTIFY_STALE_NOTIFY`.
3. `bridge-branch-drift-xmatters-note-tag-sync.mjs` + `LERTIVAINT_BRANCH_DRIFT_XMATTERS_NOTE_TAG_SYNC`.

## Sonraki

Vulkan present queue completion fence; audit replicate notify stale; drift ServiceNow catalog tag sync.

# ADR-129: Faz 88 — Present queue swapchain tick align, event notify stale, xMatters note tag sync

## Durum

Kabul — spike.

## Karar

1. `LERTIVAINT_VULKAN_PRESENT_QUEUE_SWAPCHAIN_TICK_ALIGN=1` → present queue swapchain tick align spike (`vulkan_present_queue_swapchain_tick_align_spike`, `stage_osr_gpu_vk_present_queue_swapchain_tick_align_view`).
2. `notify-grafana-audit-event-notify-stale.mjs` + `LERTIVAINT_GRAFANA_AUDIT_EVENT_NOTIFY_STALE_NOTIFY` (Faz 88 verify bundle).
3. `bridge-branch-drift-xmatters-note-tag-sync.mjs` + `LERTIVAINT_BRANCH_DRIFT_XMATTERS_NOTE_TAG_SYNC`.

## Sonraki

Vulkan present queue frame pacing latch; audit replicate notify stale; drift ServiceNow catalog tag sync.

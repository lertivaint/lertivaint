# ADR-134: Faz 93 — Present queue submit throttle gate, presign expiry stale notify, Jira component tag sync

## Durum

Kabul — spike.

## Karar

1. `LERTIVAINT_VULKAN_PRESENT_QUEUE_SUBMIT_THROTTLE_GATE=1` → present queue submit throttle gate spike (`vulkan_present_queue_submit_throttle_gate_spike`, `stage_osr_gpu_vk_present_queue_submit_throttle_gate_view`).
2. `notify-grafana-audit-presign-expiry-stale.mjs` + `LERTIVAINT_GRAFANA_AUDIT_PRESIGN_EXPIRY_STALE_NOTIFY` (Faz 93 verify bundle).
3. `bridge-branch-drift-jira-component-tag-sync.mjs` + `LERTIVAINT_BRANCH_DRIFT_JIRA_COMPONENT_TAG_SYNC`.

## Sonraki

Vulkan present queue retire defer gate; audit replication lag stale notify; drift GitLab MR label tag sync.

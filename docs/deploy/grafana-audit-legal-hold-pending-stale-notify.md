# Grafana audit legal hold pending stale notify

Spike notifier when a pending legal hold exceeds the stale-hours threshold.

- Env: `LERTIVAINT_GRAFANA_AUDIT_LEGAL_HOLD_PENDING_STALE_NOTIFY=1`
- Webhook: `GRAFANA_AUDIT_LEGAL_HOLD_PENDING_STALE_WEBHOOK_URL`
- `scripts/notify-grafana-audit-legal-hold-pending-stale.mjs`
- `scripts/verify-grafana-audit-legal-hold-pending-stale-notify.mjs`

See `grafana-audit-legal-hold-pending-stale-notify.example.json`.

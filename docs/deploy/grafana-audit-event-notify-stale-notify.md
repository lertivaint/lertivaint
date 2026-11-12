# Grafana audit event notify stale notify

Spike webhook when the audit SNS/event notify marker exceeds a stale threshold.

## Environment

- `LERTIVAINT_GRAFANA_AUDIT_EVENT_NOTIFY_STALE_NOTIFY=1`
- `GRAFANA_AUDIT_EVENT_NOTIFY_STALE_WEBHOOK_URL`

## Scripts

- `scripts/notify-grafana-audit-event-notify-stale.mjs`
- `scripts/verify-grafana-audit-event-notify-stale-notify.mjs`

## Example

See `grafana-audit-event-notify-stale-notify.example.json`.

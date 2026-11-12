# Grafana audit access log gap stale notify

Spike webhook when the audit access log stream gap exceeds a stale threshold.

## Environment

- `LERTIVAINT_GRAFANA_AUDIT_ACCESS_LOG_GAP_STALE_NOTIFY=1`
- `GRAFANA_AUDIT_ACCESS_LOG_GAP_STALE_WEBHOOK_URL`

## Scripts

- `scripts/notify-grafana-audit-access-log-gap-stale.mjs`
- `scripts/verify-grafana-audit-access-log-gap-stale-notify.mjs`

## Example

See `grafana-audit-access-log-gap-stale-notify.example.json`.

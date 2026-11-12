# Grafana audit access log ship stale notify

Spike webhook when the audit access log ship marker exceeds a stale threshold.

## Environment

- `LERTIVAINT_GRAFANA_AUDIT_ACCESS_LOG_SHIP_STALE_NOTIFY=1`
- `GRAFANA_AUDIT_ACCESS_LOG_SHIP_STALE_WEBHOOK_URL`

## Scripts

- `scripts/notify-grafana-audit-access-log-ship-stale.mjs`
- `scripts/verify-grafana-audit-access-log-ship-stale-notify.mjs`

## Example

See `grafana-audit-access-log-ship-stale-notify.example.json`.

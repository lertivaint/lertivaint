# Grafana audit replicate notify stale notify

Spike webhook when the audit cross-region replicate marker exceeds a stale threshold.

## Environment

- `LERTIVAINT_GRAFANA_AUDIT_REPLICATE_NOTIFY_STALE_NOTIFY=1`
- `GRAFANA_AUDIT_REPLICATE_NOTIFY_STALE_WEBHOOK_URL`

## Scripts

- `scripts/notify-grafana-audit-replicate-notify-stale.mjs`
- `scripts/verify-grafana-audit-replicate-notify-stale-notify.mjs`

## Example

See `grafana-audit-replicate-notify-stale-notify.example.json`.

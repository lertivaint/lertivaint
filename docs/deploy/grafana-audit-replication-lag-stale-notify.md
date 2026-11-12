# Grafana audit replication lag stale notify

Spike webhook when replication lag on the compliance audit object exceeds a stale threshold.

## Environment

- `LERTIVAINT_GRAFANA_AUDIT_REPLICATION_LAG_STALE_NOTIFY=1`
- `GRAFANA_AUDIT_REPLICATION_LAG_STALE_WEBHOOK_URL`

## Scripts

- `scripts/notify-grafana-audit-replication-lag-stale.mjs`
- `scripts/verify-grafana-audit-replication-lag-stale-notify.mjs`

## Example

See `grafana-audit-replication-lag-stale-notify.example.json`.

# Grafana audit replication lag notification

Webhook when compliance object replication lag exceeds threshold.

## Env

- `LERTIVAINT_GRAFANA_AUDIT_REPLICATION_LAG_NOTIFY=1`
- `GRAFANA_AUDIT_REPLICATION_LAG_WEBHOOK_URL`

## Dry-run

```bash
node scripts/notify-grafana-audit-replication-lag.mjs --dry-run
```

Example: `grafana-audit-replication-lag-notify.example.json`.

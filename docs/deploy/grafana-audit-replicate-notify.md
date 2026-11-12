# Grafana audit cross-region replicate notification

Webhook when compliance audit object replication completes in the destination region.

## Env

- `LERTIVAINT_GRAFANA_AUDIT_REPLICATE_NOTIFY=1`
- `GRAFANA_AUDIT_REPLICATE_WEBHOOK_URL`

## Script

```bash
node scripts/notify-grafana-audit-replicate.mjs --dry-run
```

Example: `grafana-audit-replicate-notify.example.json`.

# Grafana audit Glacier restore notification

Sends a webhook when a compliance object Glacier restore completes.

## Env

- `LERTIVAINT_GRAFANA_AUDIT_GLACIER_RESTORE_NOTIFY=1`
- `GRAFANA_AUDIT_RESTORE_WEBHOOK_URL`

## Script

```bash
node scripts/notify-grafana-audit-glacier-restore.mjs --dry-run
```

Example: `grafana-audit-glacier-restore-notify.example.json`.

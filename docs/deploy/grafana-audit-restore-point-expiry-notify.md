# Grafana audit restore point expiry notification

Webhook when a compliance restore point nears PITR expiry.

## Env

- `LERTIVAINT_GRAFANA_AUDIT_RESTORE_POINT_EXPIRY_NOTIFY=1`
- `GRAFANA_AUDIT_RESTORE_POINT_EXPIRY_WEBHOOK_URL`

## Dry-run

```bash
node scripts/notify-grafana-audit-restore-point-expiry.mjs --dry-run
```

Example: `grafana-audit-restore-point-expiry-notify.example.json`.

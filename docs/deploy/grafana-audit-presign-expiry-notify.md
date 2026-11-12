# Grafana audit presign GET expiry notification

Webhook when a presigned GET URL for a compliance object is about to expire.

## Env

- `LERTIVAINT_GRAFANA_AUDIT_PRESIGN_EXPIRY_NOTIFY=1`
- `GRAFANA_AUDIT_PRESIGN_WEBHOOK_URL`

## Script

```bash
node scripts/notify-grafana-audit-presign-expiry.mjs --dry-run
```

Example: `grafana-audit-presign-expiry-notify.example.json`.

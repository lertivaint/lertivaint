# Grafana audit Glacier archive notification

Webhook when compliance objects enter Glacier archive storage class.

## Env

- `LERTIVAINT_GRAFANA_AUDIT_GLACIER_ARCHIVE_NOTIFY=1`
- `GRAFANA_AUDIT_GLACIER_ARCHIVE_WEBHOOK_URL`

## Dry-run

```bash
node scripts/notify-grafana-audit-glacier-archive.mjs --dry-run
```

Example: `grafana-audit-glacier-archive-notify.example.json`.

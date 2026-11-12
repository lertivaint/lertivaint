# Grafana audit WORM lock completion notification

Webhook when object lock is applied on a compliance audit object.

## Env

- `LERTIVAINT_GRAFANA_AUDIT_WORM_LOCK_COMPLETE_NOTIFY=1`
- `GRAFANA_AUDIT_WORM_WEBHOOK_URL`

## Script

```bash
node scripts/notify-grafana-audit-worm-lock-complete.mjs --dry-run
```

Example: `grafana-audit-worm-lock-complete-notify.example.json`.

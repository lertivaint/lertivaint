# Grafana audit MFA delete completion notification

Webhook when MFA-protected delete completes on a compliance audit object.

## Env

- `LERTIVAINT_GRAFANA_AUDIT_MFA_DELETE_COMPLETE_NOTIFY=1`
- `GRAFANA_AUDIT_MFA_DELETE_WEBHOOK_URL`

## Script

```bash
node scripts/notify-grafana-audit-mfa-delete-complete.mjs --dry-run
```

Example: `grafana-audit-mfa-delete-complete-notify.example.json`.

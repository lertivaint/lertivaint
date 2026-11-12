# Grafana audit legal-hold release notification

Webhook when a compliance object legal hold is released.

## Env

- `LERTIVAINT_GRAFANA_AUDIT_LEGAL_HOLD_RELEASE_NOTIFY=1`
- `GRAFANA_AUDIT_LEGAL_HOLD_WEBHOOK_URL`

## Script

```bash
node scripts/notify-grafana-audit-legal-hold-release.mjs --dry-run
```

Example: `grafana-audit-legal-hold-release-notify.example.json`.

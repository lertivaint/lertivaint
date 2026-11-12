# Grafana audit legal hold pending notification

Webhook when a compliance object legal hold remains pending past SLA.

## Env

- `LERTIVAINT_GRAFANA_AUDIT_LEGAL_HOLD_PENDING_NOTIFY=1`
- `GRAFANA_AUDIT_LEGAL_HOLD_PENDING_WEBHOOK_URL`

## Dry-run

```bash
node scripts/notify-grafana-audit-legal-hold-pending.mjs --dry-run
```

Example: `grafana-audit-legal-hold-pending-notify.example.json`.

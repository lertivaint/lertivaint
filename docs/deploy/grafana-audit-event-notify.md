# Grafana audit event notification

Publishes a compliance object change event to SNS (or dry-run).

## Env

- `LERTIVAINT_GRAFANA_AUDIT_EVENT_NOTIFY=1`
- `GRAFANA_AUDIT_SNS_TOPIC_ARN`

## Script

```bash
node scripts/notify-grafana-audit-event.mjs --dry-run
```

Example: `grafana-audit-event-notify.example.json`.

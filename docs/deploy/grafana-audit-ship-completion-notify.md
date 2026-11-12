# Grafana audit ship completion notification

Webhook when compliance audit JSONL ship completes to object store.

## Env

- `LERTIVAINT_GRAFANA_AUDIT_SHIP_COMPLETION_NOTIFY=1`
- `GRAFANA_AUDIT_SHIP_COMPLETION_WEBHOOK_URL`

## Dry-run

```bash
node scripts/notify-grafana-audit-ship-completion.mjs --dry-run
```

Example: `grafana-audit-ship-completion-notify.example.json`.

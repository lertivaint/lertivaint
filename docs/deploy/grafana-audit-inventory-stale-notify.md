# Grafana audit inventory stale notification

Webhook when compliance bucket inventory manifest exceeds freshness threshold.

## Env

- `LERTIVAINT_GRAFANA_AUDIT_INVENTORY_STALE_NOTIFY=1`
- `GRAFANA_AUDIT_INVENTORY_STALE_WEBHOOK_URL`

## Dry-run

```bash
node scripts/notify-grafana-audit-inventory-stale.mjs --dry-run
```

Example: `grafana-audit-inventory-stale-notify.example.json`.

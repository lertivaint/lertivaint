# Grafana audit inventory delivery notification

Webhook when the compliance bucket inventory manifest delivery completes.

## Env

- `LERTIVAINT_GRAFANA_AUDIT_INVENTORY_DELIVERY_NOTIFY=1`
- `GRAFANA_AUDIT_INVENTORY_WEBHOOK_URL`

## Script

```bash
node scripts/notify-grafana-audit-inventory-delivery.mjs --dry-run
```

Example: `grafana-audit-inventory-delivery-notify.example.json`.

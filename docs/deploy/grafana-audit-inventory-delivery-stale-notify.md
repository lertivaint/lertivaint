# Grafana audit inventory delivery stale notify

Spike webhook when the audit inventory delivery marker exceeds a stale threshold.

## Environment

- `LERTIVAINT_GRAFANA_AUDIT_INVENTORY_DELIVERY_STALE_NOTIFY=1`
- `GRAFANA_AUDIT_INVENTORY_DELIVERY_STALE_WEBHOOK_URL`

## Scripts

- `scripts/notify-grafana-audit-inventory-delivery-stale.mjs`
- `scripts/verify-grafana-audit-inventory-delivery-stale-notify.mjs`

## Example

See `grafana-audit-inventory-delivery-stale-notify.example.json`.

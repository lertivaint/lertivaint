# Grafana audit WORM lock pending notification

Webhook when compliance object WORM lock remains pending past SLA.

## Env

- `LERTIVAINT_GRAFANA_AUDIT_WORM_LOCK_PENDING_NOTIFY=1`
- `GRAFANA_AUDIT_WORM_LOCK_PENDING_WEBHOOK_URL`

## Dry-run

```bash
node scripts/notify-grafana-audit-worm-lock-pending.mjs --dry-run
```

Example: `grafana-audit-worm-lock-pending-notify.example.json`.

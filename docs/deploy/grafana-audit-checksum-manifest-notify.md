# Grafana audit checksum manifest notification

Webhook when the compliance bucket checksum manifest is published.

## Env

- `LERTIVAINT_GRAFANA_AUDIT_CHECKSUM_MANIFEST_NOTIFY=1`
- `GRAFANA_AUDIT_CHECKSUM_WEBHOOK_URL`

## Script

```bash
node scripts/notify-grafana-audit-checksum-manifest.mjs --dry-run
```

Example: `grafana-audit-checksum-manifest-notify.example.json`.

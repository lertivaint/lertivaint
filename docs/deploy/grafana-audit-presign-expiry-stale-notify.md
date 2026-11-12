# Grafana audit presign expiry stale notify

Spike webhook when a presigned audit GET URL exceeds a stale expiry threshold.

## Environment

- `LERTIVAINT_GRAFANA_AUDIT_PRESIGN_EXPIRY_STALE_NOTIFY=1`
- `GRAFANA_AUDIT_PRESIGN_EXPIRY_STALE_WEBHOOK_URL`

## Scripts

- `scripts/notify-grafana-audit-presign-expiry-stale.mjs`
- `scripts/verify-grafana-audit-presign-expiry-stale-notify.mjs`

## Example

See `grafana-audit-presign-expiry-stale-notify.example.json`.

# Grafana audit multipart upload stale notify

Spike webhook when the audit multipart upload marker exceeds a stale threshold.

## Environment

- `LERTIVAINT_GRAFANA_AUDIT_MULTIPART_UPLOAD_STALE_NOTIFY=1`
- `GRAFANA_AUDIT_MULTIPART_UPLOAD_STALE_WEBHOOK_URL`

## Scripts

- `scripts/notify-grafana-audit-multipart-upload-stale.mjs`
- `scripts/verify-grafana-audit-multipart-upload-stale-notify.mjs`

## Example

See `grafana-audit-multipart-upload-stale-notify.example.json`.

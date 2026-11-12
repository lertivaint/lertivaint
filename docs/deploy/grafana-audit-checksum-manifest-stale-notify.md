# Grafana audit checksum manifest stale notify

Spike webhook when the compliance checksum manifest exceeds a stale threshold.

## Environment

- `LERTIVAINT_GRAFANA_AUDIT_CHECKSUM_MANIFEST_STALE_NOTIFY=1`
- `GRAFANA_AUDIT_CHECKSUM_MANIFEST_STALE_WEBHOOK_URL`

## Scripts

- `scripts/notify-grafana-audit-checksum-manifest-stale.mjs`
- `scripts/verify-grafana-audit-checksum-manifest-stale-notify.mjs`

## Example

See `grafana-audit-checksum-manifest-stale-notify.example.json`.

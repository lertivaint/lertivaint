# Grafana audit ship completion stale notify

Spike webhook when the audit ship completion marker exceeds a stale threshold.

## Environment

- `LERTIVAINT_GRAFANA_AUDIT_SHIP_COMPLETION_STALE_NOTIFY=1`
- `GRAFANA_AUDIT_SHIP_COMPLETION_STALE_WEBHOOK_URL`

## Scripts

- `scripts/notify-grafana-audit-ship-completion-stale.mjs`
- `scripts/verify-grafana-audit-ship-completion-stale-notify.mjs`

## Example

See `grafana-audit-ship-completion-stale-notify.example.json`.

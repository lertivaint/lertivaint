# Grafana audit MFA delete pending notify

Spike webhook when an MFA-governed delete marker remains pending on the compliance audit object.

## Environment

- `LERTIVAINT_GRAFANA_AUDIT_MFA_DELETE_PENDING_NOTIFY=1`
- `GRAFANA_AUDIT_MFA_DELETE_PENDING_WEBHOOK_URL`

## Scripts

- `scripts/notify-grafana-audit-mfa-delete-pending.mjs`
- `scripts/verify-grafana-audit-mfa-delete-pending-notify.mjs`

## Example

See `grafana-audit-mfa-delete-pending-notify.example.json`.

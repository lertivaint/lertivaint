# Grafana org live-apply gate

Live `apply-grafana-contact.mjs` POST must pass an explicit org gate — dry-run is unaffected.

## Gate

Set `LERTIVAINT_GRAFANA_ORG_APPLY_GATE=1` in the workflow job (or locally) **in addition to** `LERTIVAINT_GRAFANA_CONTACT_APPLY=1` and org secrets.

Manifest: [`grafana-org-apply-gate.json`](grafana-org-apply-gate.json).

## Verify

```bash
node scripts/verify-grafana-org-apply-gate.mjs
```

HTTP: `GET /v1/status/grafana-org-apply-gate`.

# Grafana org secrets (GitHub Actions)

Live Grafana contact apply from CI needs org or repository secrets — never commit values.

## Required secret names

| Secret | Used by |
|--------|---------|
| `LERTIVAINT_GRAFANA_CONTACT_API_URL` | `apply-grafana-contact.mjs` |
| `LERTIVAINT_GRAFANA_CONTACT_API_TOKEN` | `apply-grafana-contact.mjs` |

Manifest: [`grafana-org-secrets.manifest.json`](grafana-org-secrets.manifest.json).

## Workflows

- `.github/workflows/grafana-contact-schedule.yml` — weekly dry-run; `workflow_dispatch` + `apply_live` reads these secrets.

## Verify

```bash
node scripts/verify-grafana-org-secrets.mjs
```

HTTP: `GET /v1/status/grafana-org-secrets`.

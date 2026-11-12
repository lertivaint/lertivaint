# Branch protection drift → Grafana alert

When drift detect fails, route an alert via the example rule group (spike — validates YAML + drift dry-run in CI).

## Env

| Variable | Purpose |
|----------|---------|
| `LERTIVAINT_BRANCH_DRIFT_GRAFANA_ALERT` | Enable live provisioning path |
| `LERTIVAINT_BRANCH_PROTECT_DRIFT_DETECT` | Drift detect must run first |
| `LERTIVAINT_GRAFANA_ORG_APPLY_GATE` | Required for live Grafana apply |

## Commands

```bash
node scripts/detect-branch-protection-drift.mjs --dry-run
node scripts/apply-branch-drift-grafana-alert.mjs --dry-run
```

HTTP: `GET /v1/status/branch-drift-grafana-alert`.

Rule example: `docs/grafana/branch-drift-alert.example.yaml`.

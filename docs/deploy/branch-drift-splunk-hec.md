# Branch protection drift → Splunk HEC

POST a Splunk HTTP Event Collector event after drift dry-run (spike).

## Env

| Variable | Purpose |
|----------|---------|
| `LERTIVAINT_BRANCH_DRIFT_SPLUNK_HEC` | Enable live HEC POST |
| `SPLUNK_HEC_URL` | HEC collector URL |
| `SPLUNK_HEC_TOKEN` | HEC token |
| `LERTIVAINT_BRANCH_PROTECT_DRIFT_DETECT` | Drift detect prerequisite |

## Commands

```bash
node scripts/detect-branch-protection-drift.mjs --dry-run
node scripts/bridge-branch-drift-splunk-hec.mjs --dry-run
```

HTTP: `GET /v1/status/branch-drift-splunk-hec`.

Example: `docs/deploy/branch-drift-splunk-hec.example.json`.

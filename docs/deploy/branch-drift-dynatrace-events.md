# Branch protection drift → Dynatrace

Ingest a custom event to Dynatrace after drift dry-run (spike).

## Env

| Variable | Purpose |
|----------|---------|
| `LERTIVAINT_BRANCH_DRIFT_DYNATRACE_EVENTS` | Enable live ingest |
| `DYNATRACE_API_TOKEN` | API token with event ingest |
| `DYNATRACE_ENV_URL` | Environment URL (e.g. `https://xxx.live.dynatrace.com`) |
| `LERTIVAINT_BRANCH_PROTECT_DRIFT_DETECT` | Drift detect prerequisite |

## Commands

```bash
node scripts/detect-branch-protection-drift.mjs --dry-run
node scripts/bridge-branch-drift-dynatrace-events.mjs --dry-run
```

HTTP: `GET /v1/status/branch-drift-dynatrace-events`.

Example: `docs/deploy/branch-drift-dynatrace-events.example.json`.

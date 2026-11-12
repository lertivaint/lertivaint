# Branch drift → Sumo Logic

Posts drift summary to an HTTP collector after `detect-branch-protection-drift.mjs --dry-run`.

## Env

- `LERTIVAINT_BRANCH_DRIFT_SUMO_LOGIC=1`
- `SUMO_LOGIC_HTTP_COLLECTOR_URL`

## Script

```bash
node scripts/bridge-branch-drift-sumo-logic.mjs --dry-run
```

Example payload: `branch-drift-sumo-logic.example.json`.

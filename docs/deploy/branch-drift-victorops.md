# Branch drift → Splunk On-Call (VictorOps)

Routes drift summary to VictorOps after `detect-branch-protection-drift.mjs --dry-run`.

## Env

- `LERTIVAINT_BRANCH_DRIFT_VICTOROPS_ROUTE=1`
- `VICTOROPS_ROUTING_KEY`

## Script

```bash
node scripts/bridge-branch-drift-victorops.mjs --dry-run
```

Example payload: `branch-drift-victorops.example.json`.

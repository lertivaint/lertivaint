# Branch drift → Opsgenie escalation

Attaches an escalation policy after drift detect dry-run.

## Env

- `LERTIVAINT_BRANCH_DRIFT_OPSGENIE_ESCALATION=1`
- `OPSGENIE_API_KEY`

## Script

```bash
node scripts/bridge-branch-drift-opsgenie-escalation.mjs --dry-run
```

Example: `branch-drift-opsgenie-escalation.example.json`.

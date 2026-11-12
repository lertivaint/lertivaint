# Branch drift → Zenduty on-call override

Sets a Zenduty on-call override after drift detect dry-run.

## Env

- `LERTIVAINT_BRANCH_DRIFT_ZENDUTY_ONCALL_OVERRIDE=1`
- `ZENDUTY_API_KEY`

## Dry-run

```bash
node scripts/bridge-branch-drift-zenduty-oncall-override.mjs --dry-run
```

Example: `branch-drift-zenduty-oncall-override.example.json`.

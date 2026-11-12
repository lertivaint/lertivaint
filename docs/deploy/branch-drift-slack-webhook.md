# Branch protection drift → Slack webhook

Notify on-call Slack when drift detect runs (spike validates payload + drift dry-run in CI).

## Env

| Variable | Purpose |
|----------|---------|
| `LERTIVAINT_BRANCH_DRIFT_SLACK_WEBHOOK` | Enable live POST |
| `LERTIVAINT_SLACK_WEBHOOK_URL` | Incoming webhook URL |
| `LERTIVAINT_BRANCH_PROTECT_DRIFT_DETECT` | Drift detect prerequisite |

## Commands

```bash
node scripts/detect-branch-protection-drift.mjs --dry-run
node scripts/notify-branch-drift-slack.mjs --dry-run
```

HTTP: `GET /v1/status/branch-drift-slack-webhook`.

Example payload: `docs/deploy/branch-drift-slack-webhook.example.json`.

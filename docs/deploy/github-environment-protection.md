# GitHub Environment protection (spike)

Configure in **Settings → Environments** using `environment-protection-rules.json` as the target shape.

| Environment | Reviewers | Branch policy |
|-------------|-----------|---------------|
| `production` | 1 required | `main` only |
| `staging` | optional | `main` only |

`deploy.yml` matrix jobs bind to these environment names; approvals gate production artifacts.

# Branch protection ↔ environment protection

GitHub **branch protection** on `main` and **environment protection** for `production` / `staging` must stay aligned so deploy workflows cannot bypass review rules.

## Manifest

- JSON: [`branch-protection-environment-link.json`](branch-protection-environment-link.json)
- Environment rules: [`environment-protection-rules.json`](environment-protection-rules.json)
- Org reviewer spike: [`org-reviewer-enforcement.md`](org-reviewer-enforcement.md)

## Expected linkage

| Layer | Rule |
|-------|------|
| Branch `main` | Required checks: `check`, `rust` |
| Environment `production` | At least one reviewer; deployment branch `main` only |
| Environment `staging` | Deployment branch `main`; optional wait timer |
| Deploy workflow | Uses `environment:` matrix + validate scripts before deploy |

## Verify

```bash
node scripts/verify-branch-protection-environment-link.mjs
```

HTTP status (integration spike): `GET /v1/status/branch-protection-link`.

# GitHub PAT scope audit (branch protection)

Live branch-protection apply (future `gh api`) requires a PAT with sufficient scopes and an explicit audit env flag.

## Required scopes (spike manifest)

- `repo` — branch protection on `main`
- `admin:repo_hook` — optional hooks alignment (documented for org policy)

Manifest: [`github-pat-scope-audit.json`](github-pat-scope-audit.json).

## Audit flow

1. `node scripts/audit-github-pat-scope.mjs --dry-run`
2. For live path: set `LERTIVAINT_GITHUB_PAT_SCOPE_AUDIT=1` + `LERTIVAINT_GITHUB_BRANCH_PROTECT_APPLY=1` + `GITHUB_TOKEN`

`apply-github-branch-protection.mjs` enforces the audit gate before any live apply.

## Verify

```bash
node scripts/verify-github-pat-scope-audit.mjs
```

HTTP: `GET /v1/status/github-pat-scope`.

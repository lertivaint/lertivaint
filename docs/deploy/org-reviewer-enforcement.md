# Org reviewer enforcement (spike)

GitHub **Organization → Settings → Environments** must mirror `environment-protection-rules.json`:

1. **production**: enable *Required reviewers* (≥1), disable self-approval if policy requires it.
2. **staging**: optional reviewers; faster path for store-sigv4 artifacts.

`deploy.yml` matrix jobs use `environment: ${{ matrix.environment }}` so merges to `main` cannot publish production artifacts without approval when org rules are applied.

Verify locally: `node scripts/verify-org-environment-reviewer-policy.mjs`.

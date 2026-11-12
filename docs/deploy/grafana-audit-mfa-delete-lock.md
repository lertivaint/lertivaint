# Grafana audit — MFA delete lock

Enable bucket-level MFA delete on the object store that holds compliance audit JSONL.

## Env

| Variable | Purpose |
|----------|---------|
| `LERTIVAINT_GRAFANA_AUDIT_MFA_DELETE_LOCK` | Enable live apply |
| `LERTIVAINT_OBJECT_STORE_URL` | Store base |
| `LERTIVAINT_OBJECT_STORE_SIGV4` | Required for live path |

Example: `docs/deploy/grafana-audit-mfa-delete-lock.example.json`.

```bash
node scripts/apply-grafana-audit-mfa-delete-lock.mjs --dry-run
```

HTTP: `GET /v1/status/grafana-audit-mfa-delete-lock`.

# Grafana audit — bucket policy lock

Apply an IAM/bucket policy that denies object delete on the compliance audit prefix.

## Env

| Variable | Purpose |
|----------|---------|
| `LERTIVAINT_GRAFANA_AUDIT_BUCKET_POLICY_LOCK` | Enable live policy PUT |
| `LERTIVAINT_OBJECT_STORE_URL` | Store base |
| `LERTIVAINT_OBJECT_STORE_SIGV4` | Required for live path |
| `LERTIVAINT_GRAFANA_AUDIT_OBJECT_PREFIX` | Protected prefix |

Example: `docs/deploy/grafana-audit-bucket-policy-lock.example.json`.

```bash
node scripts/apply-grafana-audit-bucket-policy-lock.mjs --dry-run
```

HTTP: `GET /v1/status/grafana-audit-bucket-policy-lock`.

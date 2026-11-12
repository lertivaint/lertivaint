# Grafana audit — WORM lock

Enable COMPLIANCE-mode object lock (write-once-read-many) on audit objects.

## Env

| Variable | Purpose |
|----------|---------|
| `LERTIVAINT_GRAFANA_AUDIT_WORM_LOCK` | Enable live WORM apply |
| `LERTIVAINT_OBJECT_STORE_URL` | Store base |
| `LERTIVAINT_OBJECT_STORE_SIGV4` | Required for live path |

Example: `docs/deploy/grafana-audit-worm-lock.example.json`.

```bash
node scripts/apply-grafana-audit-worm-lock.mjs --dry-run
```

HTTP: `GET /v1/status/grafana-audit-worm-lock`.

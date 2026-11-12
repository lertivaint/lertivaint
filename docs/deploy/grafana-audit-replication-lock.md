# Grafana audit — replication lock

Enable cross-region replication for the compliance audit object prefix.

## Env

| Variable | Purpose |
|----------|---------|
| `LERTIVAINT_GRAFANA_AUDIT_REPLICATION_LOCK` | Enable live apply |
| `LERTIVAINT_OBJECT_STORE_URL` | Source store |
| `LERTIVAINT_OBJECT_STORE_SIGV4` | Required for live path |

Example: `docs/deploy/grafana-audit-replication-lock.example.json`.

```bash
node scripts/apply-grafana-audit-replication-lock.mjs --dry-run
```

HTTP: `GET /v1/status/grafana-audit-replication-lock`.

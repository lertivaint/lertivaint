# Grafana audit — restore point

Register a restore point manifest for the compliance audit object (spike).

## Env

| Variable | Purpose |
|----------|---------|
| `LERTIVAINT_GRAFANA_AUDIT_RESTORE_POINT` | Enable live apply |
| `LERTIVAINT_OBJECT_STORE_URL` | Store base |
| `LERTIVAINT_OBJECT_STORE_SIGV4` | Required for live path |

Example: `docs/deploy/grafana-audit-restore-point.example.json`.

```bash
node scripts/apply-grafana-audit-restore-point.mjs --dry-run
```

HTTP: `GET /v1/status/grafana-audit-restore-point`.

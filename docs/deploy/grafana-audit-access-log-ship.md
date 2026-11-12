# Grafana audit access log ship

Uploads a compliance access-log bundle for audit prefix reads.

## Env

- `LERTIVAINT_GRAFANA_AUDIT_ACCESS_LOG_SHIP=1`
- `LERTIVAINT_OBJECT_STORE_URL` + `LERTIVAINT_OBJECT_STORE_SIGV4=1` for live path

## Script

```bash
node scripts/ship-grafana-audit-access-log.mjs --dry-run
```

Example: `grafana-audit-access-log-ship.example.json`.

# Grafana audit → object store

After JSONL export, ship compliance logs to the configured object store.

## Env

| Variable | Purpose |
|----------|---------|
| `LERTIVAINT_GRAFANA_AUDIT_OBJECT_STORE` | Enable ship (non–dry-run) |
| `LERTIVAINT_OBJECT_STORE_URL` | Store base (`s3://` + endpoint when compat) |
| `LERTIVAINT_GRAFANA_APPLY_AUDIT_PATH` | Source JSONL (default `dist/grafana-apply-audit.jsonl`) |
| `LERTIVAINT_GRAFANA_AUDIT_OBJECT_KEY` | Object key (default `compliance/grafana-apply-audit.jsonl`) |

## Commands

```bash
node scripts/export-grafana-apply-audit.mjs
node scripts/ship-grafana-apply-audit.mjs --dry-run
```

HTTP: `GET /v1/status/grafana-audit-ship`.

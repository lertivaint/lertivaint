# Grafana audit — presigned GET

Read compliance JSONL via presigned GET (after PUT/SigV4 ship spikes).

## Env

| Variable | Purpose |
|----------|---------|
| `LERTIVAINT_GRAFANA_AUDIT_PRESIGN_GET` | Enable live presign path |
| `LERTIVAINT_OBJECT_STORE_PRESIGN` or `LERTIVAINT_OBJECT_STORE_SIGV4` | Signing mode |
| `LERTIVAINT_OBJECT_STORE_URL` | Store base |
| `LERTIVAINT_OBJECT_STORE_PRESIGN_EXPIRES` | TTL seconds (default `900`) |
| `LERTIVAINT_GRAFANA_AUDIT_OBJECT_KEY` | Object key |

## Commands

```bash
node scripts/export-grafana-apply-audit.mjs
node scripts/presign-get-grafana-audit.mjs --dry-run
```

HTTP: `GET /v1/status/grafana-audit-presign-get`.

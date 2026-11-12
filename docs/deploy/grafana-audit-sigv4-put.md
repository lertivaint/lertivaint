# Grafana audit → object store (SigV4 PUT)

Ship compliance JSONL with explicit SigV4 signing (after plain ship spike).

## Env

| Variable | Purpose |
|----------|---------|
| `LERTIVAINT_GRAFANA_AUDIT_SIGV4_PUT` | Enable live SigV4 PUT |
| `LERTIVAINT_OBJECT_STORE_SIGV4` | Must be `1` for live PUT |
| `LERTIVAINT_OBJECT_STORE_URL` | Store base |
| `LERTIVAINT_S3_REGION` | Signing region (default `us-east-1`) |
| `LERTIVAINT_GRAFANA_APPLY_AUDIT_PATH` | Source JSONL |
| `LERTIVAINT_GRAFANA_AUDIT_OBJECT_KEY` | Object key |

## Commands

```bash
node scripts/export-grafana-apply-audit.mjs
node scripts/put-grafana-audit-sigv4.mjs --dry-run
```

HTTP: `GET /v1/status/grafana-audit-sigv4-put`.

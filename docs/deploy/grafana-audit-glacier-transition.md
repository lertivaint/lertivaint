# Grafana audit — glacier transition

Lifecycle rule to transition compliance JSONL to Glacier after retention window.

## Env

| Variable | Purpose |
|----------|---------|
| `LERTIVAINT_GRAFANA_AUDIT_GLACIER_TRANSITION` | Enable live transition apply |
| `LERTIVAINT_OBJECT_STORE_URL` | Store base |
| `LERTIVAINT_OBJECT_STORE_SIGV4` | Required for live path |
| `LERTIVAINT_GRAFANA_AUDIT_OBJECT_KEY` | Object key prefix |

Policy: `docs/deploy/grafana-audit-glacier-policy.example.json`.

```bash
node scripts/transition-grafana-audit-glacier.mjs --dry-run
```

HTTP: `GET /v1/status/grafana-audit-glacier`.

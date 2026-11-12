# Grafana audit — legal hold

Place an object-lock legal hold on the compliance audit JSONL before glacier transitions.

## Env

| Variable | Purpose |
|----------|---------|
| `LERTIVAINT_GRAFANA_AUDIT_LEGAL_HOLD` | Enable live legal-hold apply |
| `LERTIVAINT_OBJECT_STORE_URL` | Store base |
| `LERTIVAINT_OBJECT_STORE_SIGV4` | Required for live path |
| `LERTIVAINT_GRAFANA_AUDIT_OBJECT_KEY` | Object key |

Example: `docs/deploy/grafana-audit-legal-hold.example.json`.

```bash
node scripts/apply-grafana-audit-legal-hold.mjs --dry-run
```

HTTP: `GET /v1/status/grafana-audit-legal-hold`.

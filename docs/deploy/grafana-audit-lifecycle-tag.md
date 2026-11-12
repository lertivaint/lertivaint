# Grafana audit — object lifecycle tags

Apply retention / compliance tags on the audit JSONL object after ship.

## Env

| Variable | Purpose |
|----------|---------|
| `LERTIVAINT_GRAFANA_AUDIT_LIFECYCLE_TAG` | Enable live tagging |
| `LERTIVAINT_OBJECT_STORE_URL` | Store base |
| `LERTIVAINT_OBJECT_STORE_SIGV4` | Required for live tag |
| `LERTIVAINT_GRAFANA_AUDIT_OBJECT_KEY` | Object key |
| `LERTIVAINT_GRAFANA_AUDIT_RETENTION_DAYS` | Override retention (default from example) |

Tag example: `docs/deploy/grafana-audit-lifecycle-tags.example.json`.

```bash
node scripts/tag-grafana-audit-lifecycle.mjs --dry-run
```

HTTP: `GET /v1/status/grafana-audit-lifecycle-tag`.

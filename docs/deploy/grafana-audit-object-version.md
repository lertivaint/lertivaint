# Grafana audit — object versioning

Enable bucket versioning + record versionId for compliance JSONL uploads.

## Env

| Variable | Purpose |
|----------|---------|
| `LERTIVAINT_GRAFANA_AUDIT_OBJECT_VERSION` | Enable live versioning path |
| `LERTIVAINT_OBJECT_STORE_URL` | Store base |
| `LERTIVAINT_OBJECT_STORE_SIGV4` | Required for live path |
| `LERTIVAINT_GRAFANA_AUDIT_VERSION_ID` | Declared version label (default `v1`) |
| `LERTIVAINT_GRAFANA_AUDIT_OBJECT_KEY` | Object key |

Manifest: `docs/deploy/grafana-audit-version-manifest.example.json`.

```bash
node scripts/version-grafana-audit-object.mjs --dry-run
```

HTTP: `GET /v1/status/grafana-audit-object-version`.

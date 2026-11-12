# Grafana audit — inventory manifest

Write or validate a JSON inventory manifest for objects under the compliance audit prefix.

## Env

| Variable | Purpose |
|----------|---------|
| `LERTIVAINT_GRAFANA_AUDIT_INVENTORY_MANIFEST` | Enable live manifest write |
| `LERTIVAINT_OBJECT_STORE_URL` | Store base |
| `LERTIVAINT_OBJECT_STORE_SIGV4` | Required for live path |
| `LERTIVAINT_GRAFANA_AUDIT_OBJECT_PREFIX` | Key prefix |

Example: `docs/deploy/grafana-audit-inventory-manifest.example.json`.

```bash
node scripts/manifest-grafana-audit-inventory.mjs --dry-run
```

HTTP: `GET /v1/status/grafana-audit-inventory-manifest`.

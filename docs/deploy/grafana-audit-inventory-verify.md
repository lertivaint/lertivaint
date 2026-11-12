# Grafana audit inventory verify

Validates that the inventory manifest example includes required compliance object keys.

## Env

- `LERTIVAINT_GRAFANA_AUDIT_INVENTORY_VERIFY=1`
- `LERTIVAINT_OBJECT_STORE_URL` + `LERTIVAINT_OBJECT_STORE_SIGV4=1` for live path

## Script

```bash
node scripts/run-grafana-audit-inventory-verify.mjs --dry-run
```

Examples: `grafana-audit-inventory-verify.example.json`, `grafana-audit-inventory-manifest.example.json`.

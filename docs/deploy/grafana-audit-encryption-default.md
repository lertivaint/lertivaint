# Grafana audit object encryption default

Spike: apply bucket default encryption for the compliance audit prefix.

## Env

- `LERTIVAINT_GRAFANA_AUDIT_ENCRYPTION_DEFAULT=1`
- `LERTIVAINT_OBJECT_STORE_URL` + `LERTIVAINT_OBJECT_STORE_SIGV4=1` for live path

## Script

```bash
node scripts/apply-grafana-audit-encryption-default.mjs --dry-run
```

Example payload: `grafana-audit-encryption-default.example.json`.

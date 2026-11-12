# Grafana audit checksum manifest

Writes a SHA-256 checksum sidecar for the compliance audit JSONL object.

## Env

- `LERTIVAINT_GRAFANA_AUDIT_CHECKSUM_MANIFEST=1`
- `LERTIVAINT_OBJECT_STORE_URL` + `LERTIVAINT_OBJECT_STORE_SIGV4=1` for live path

## Script

```bash
node scripts/manifest-grafana-audit-checksum.mjs --dry-run
```

Example: `grafana-audit-checksum-manifest.example.json`.

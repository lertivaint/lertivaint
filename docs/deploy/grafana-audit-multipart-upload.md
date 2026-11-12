# Grafana audit multipart upload

Initiates a SigV4 multipart upload for large compliance audit JSONL.

## Env

- `LERTIVAINT_GRAFANA_AUDIT_MULTIPART_UPLOAD=1`
- `LERTIVAINT_OBJECT_STORE_URL` + `LERTIVAINT_OBJECT_STORE_SIGV4=1` for live path

## Script

```bash
node scripts/upload-grafana-audit-multipart.mjs --dry-run
```

Example: `grafana-audit-multipart-upload.example.json`.

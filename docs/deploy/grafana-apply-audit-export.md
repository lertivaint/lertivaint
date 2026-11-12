# Grafana apply audit log export

Each live (or dry-run sample) contact apply can append a JSON line for org compliance review.

## Export

```bash
node scripts/export-grafana-apply-audit.mjs
```

Set `LERTIVAINT_GRAFANA_APPLY_AUDIT_EXPORT=1` in `apply-grafana-contact.mjs` to append on successful POST.

Example format: [`../grafana/apply-audit.example.jsonl`](../grafana/apply-audit.example.jsonl).

HTTP: `GET /v1/status/grafana-apply-audit`.

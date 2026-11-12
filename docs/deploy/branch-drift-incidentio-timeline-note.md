# Branch drift → Incident.io timeline note

Appends a timeline note after drift detect dry-run.

## Env

- `LERTIVAINT_BRANCH_DRIFT_INCIDENTIO_TIMELINE_NOTE=1`
- `INCIDENT_IO_API_KEY`
- `INCIDENT_IO_API_URL`

## Dry-run

```bash
node scripts/bridge-branch-drift-incidentio-timeline-note.mjs --dry-run
```

Example: `branch-drift-incidentio-timeline-note.example.json`.

# Grafana Cloud export (spike)

1. Enable integration hints: `LERTIVAINT_GRAFANA_CLOUD_EXPORT=1`
2. Optional stack metadata: `LERTIVAINT_GRAFANA_CLOUD_STACK`, `LERTIVAINT_GRAFANA_CLOUD_PROM_URL`
3. `GET /v1/status/grafana-cloud` returns dashboard path + scrape path
4. Import `docs/grafana/osr-e2e-dashboard.json` into Grafana Cloud (UID `lertivaint-osr-e2e`)
5. Point Prometheus data source at your integration server `/v1/metrics/prometheus` (`LERTIVAINT_OSR_E2E_METRICS=1`)

Alert rules spike: `docs/grafana/osr-e2e-prometheus-alerts.yml` (import to Grafana Cloud or Prometheus). Notification channels example: `alert-notification-channels.example.json`. Enable HTTP status via `LERTIVAINT_GRAFANA_ALERT_CHANNELS=1` → `/v1/status/grafana-alerts`.

See `cloud-stack.example.json` for field names.

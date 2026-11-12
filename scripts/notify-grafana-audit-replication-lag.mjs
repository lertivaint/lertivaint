#!/usr/bin/env node
import { existsSync, readFileSync } from "node:fs";

const examplePath = "docs/deploy/grafana-audit-replication-lag-notify.example.json";
const dryRun =
  process.argv.includes("--dry-run") ||
  !process.env.LERTIVAINT_GRAFANA_AUDIT_REPLICATION_LAG_NOTIFY;

if (!existsSync(examplePath)) {
  console.error("[grafana-audit-replication-lag] missing example");
  process.exit(1);
}

const event = JSON.parse(readFileSync(examplePath, "utf8"));
if (!event.object_key || event.lag_seconds == null) {
  console.error("[grafana-audit-replication-lag] example needs object_key + lag_seconds");
  process.exit(1);
}

const webhookUrl = process.env.GRAFANA_AUDIT_REPLICATION_LAG_WEBHOOK_URL;
if (dryRun || !webhookUrl) {
  console.error(
    `[grafana-audit-replication-lag] dry-run OK — key=${event.object_key} lag=${event.lag_seconds}s${webhookUrl ? "" : " (set GRAFANA_AUDIT_REPLICATION_LAG_WEBHOOK_URL)"}`
  );
  process.exit(0);
}

console.error(
  `[grafana-audit-replication-lag] spike: replication lag notify for ${event.object_key}`
);

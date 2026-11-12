#!/usr/bin/env node
import { existsSync, readFileSync } from "node:fs";

const examplePath = "docs/deploy/grafana-audit-access-log-ship-stale-notify.example.json";
const dryRun =
  process.argv.includes("--dry-run") ||
  !process.env.LERTIVAINT_GRAFANA_AUDIT_ACCESS_LOG_SHIP_STALE_NOTIFY;

if (!existsSync(examplePath)) {
  console.error("[grafana-audit-access-log-ship-stale] missing example");
  process.exit(1);
}

const event = JSON.parse(readFileSync(examplePath, "utf8"));
if (!event.ship_id || event.stale_hours == null) {
  console.error("[grafana-audit-access-log-ship-stale] example needs ship_id + stale_hours");
  process.exit(1);
}

const webhookUrl = process.env.GRAFANA_AUDIT_ACCESS_LOG_SHIP_STALE_WEBHOOK_URL;
if (dryRun || !webhookUrl) {
  console.error(
    `[grafana-audit-access-log-ship-stale] dry-run OK — ship=${event.ship_id} stale=${event.stale_hours}h${webhookUrl ? "" : " (set GRAFANA_AUDIT_ACCESS_LOG_SHIP_STALE_WEBHOOK_URL)"}`
  );
  process.exit(0);
}

console.error(
  `[grafana-audit-access-log-ship-stale] spike: access log ship stale notify for ${event.ship_id}`
);

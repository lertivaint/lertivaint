#!/usr/bin/env node
import { existsSync, readFileSync } from "node:fs";

const examplePath = "docs/deploy/grafana-audit-access-log-gap-stale-notify.example.json";
const dryRun =
  process.argv.includes("--dry-run") ||
  !process.env.LERTIVAINT_GRAFANA_AUDIT_ACCESS_LOG_GAP_STALE_NOTIFY;

if (!existsSync(examplePath)) {
  console.error("[grafana-audit-access-log-gap-stale] missing example");
  process.exit(1);
}

const event = JSON.parse(readFileSync(examplePath, "utf8"));
if (!event.log_prefix || event.gap_minutes == null) {
  console.error("[grafana-audit-access-log-gap-stale] example needs log_prefix + gap_minutes");
  process.exit(1);
}

const webhookUrl = process.env.GRAFANA_AUDIT_ACCESS_LOG_GAP_STALE_WEBHOOK_URL;
if (dryRun || !webhookUrl) {
  console.error(
    `[grafana-audit-access-log-gap-stale] dry-run OK — prefix=${event.log_prefix} gap=${event.gap_minutes}m${webhookUrl ? "" : " (set GRAFANA_AUDIT_ACCESS_LOG_GAP_STALE_WEBHOOK_URL)"}`
  );
  process.exit(0);
}

console.error(
  `[grafana-audit-access-log-gap-stale] spike: access log gap stale notify for ${event.log_prefix}`
);

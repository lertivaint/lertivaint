#!/usr/bin/env node
import { existsSync, readFileSync } from "node:fs";

const examplePath = "docs/deploy/grafana-audit-event-notify-stale-notify.example.json";
const dryRun =
  process.argv.includes("--dry-run") ||
  !process.env.LERTIVAINT_GRAFANA_AUDIT_EVENT_NOTIFY_STALE_NOTIFY;

if (!existsSync(examplePath)) {
  console.error("[grafana-audit-event-notify-stale] missing example");
  process.exit(1);
}

const event = JSON.parse(readFileSync(examplePath, "utf8"));
if (!event.event_id || event.stale_hours == null) {
  console.error("[grafana-audit-event-notify-stale] example needs event_id + stale_hours");
  process.exit(1);
}

const webhookUrl = process.env.GRAFANA_AUDIT_EVENT_NOTIFY_STALE_WEBHOOK_URL;
if (dryRun || !webhookUrl) {
  console.error(
    `[grafana-audit-event-notify-stale] dry-run OK — event=${event.event_id} stale=${event.stale_hours}h${webhookUrl ? "" : " (set GRAFANA_AUDIT_EVENT_NOTIFY_STALE_WEBHOOK_URL)"}`
  );
  process.exit(0);
}

console.error(
  `[grafana-audit-event-notify-stale] spike: event notify stale for ${event.event_id}`
);

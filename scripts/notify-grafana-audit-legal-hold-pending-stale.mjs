#!/usr/bin/env node
import { existsSync, readFileSync } from "node:fs";

const examplePath = "docs/deploy/grafana-audit-legal-hold-pending-stale-notify.example.json";
const dryRun =
  process.argv.includes("--dry-run") ||
  !process.env.LERTIVAINT_GRAFANA_AUDIT_LEGAL_HOLD_PENDING_STALE_NOTIFY;

if (!existsSync(examplePath)) {
  console.error("[grafana-audit-legal-hold-pending-stale] missing example");
  process.exit(1);
}

const event = JSON.parse(readFileSync(examplePath, "utf8"));
if (!event.object_key || !event.hold_id || event.stale_hours == null) {
  console.error(
    "[grafana-audit-legal-hold-pending-stale] example needs object_key + hold_id + stale_hours"
  );
  process.exit(1);
}

const webhookUrl = process.env.GRAFANA_AUDIT_LEGAL_HOLD_PENDING_STALE_WEBHOOK_URL;
if (dryRun || !webhookUrl) {
  console.error(
    `[grafana-audit-legal-hold-pending-stale] dry-run OK — hold=${event.hold_id} stale=${event.stale_hours}h${webhookUrl ? "" : " (set GRAFANA_AUDIT_LEGAL_HOLD_PENDING_STALE_WEBHOOK_URL)"}`
  );
  process.exit(0);
}

console.error(
  `[grafana-audit-legal-hold-pending-stale] spike: legal hold pending stale notify for ${event.object_key}`
);

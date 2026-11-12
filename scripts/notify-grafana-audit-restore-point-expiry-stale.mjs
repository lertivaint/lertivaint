#!/usr/bin/env node
import { existsSync, readFileSync } from "node:fs";

const examplePath = "docs/deploy/grafana-audit-restore-point-expiry-stale-notify.example.json";
const dryRun =
  process.argv.includes("--dry-run") ||
  !process.env.LERTIVAINT_GRAFANA_AUDIT_RESTORE_POINT_EXPIRY_STALE_NOTIFY;

if (!existsSync(examplePath)) {
  console.error("[grafana-audit-restore-point-expiry-stale] missing example");
  process.exit(1);
}

const event = JSON.parse(readFileSync(examplePath, "utf8"));
if (!event.restore_point_id || event.stale_hours == null) {
  console.error(
    "[grafana-audit-restore-point-expiry-stale] example needs restore_point_id + stale_hours"
  );
  process.exit(1);
}

const webhookUrl = process.env.GRAFANA_AUDIT_RESTORE_POINT_EXPIRY_STALE_WEBHOOK_URL;
if (dryRun || !webhookUrl) {
  console.error(
    `[grafana-audit-restore-point-expiry-stale] dry-run OK — rp=${event.restore_point_id} stale=${event.stale_hours}h${webhookUrl ? "" : " (set GRAFANA_AUDIT_RESTORE_POINT_EXPIRY_STALE_WEBHOOK_URL)"}`
  );
  process.exit(0);
}

console.error(
  `[grafana-audit-restore-point-expiry-stale] spike: restore point expiry stale notify for ${event.restore_point_id}`
);

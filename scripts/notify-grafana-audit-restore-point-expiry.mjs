#!/usr/bin/env node
import { existsSync, readFileSync } from "node:fs";

const examplePath = "docs/deploy/grafana-audit-restore-point-expiry-notify.example.json";
const dryRun =
  process.argv.includes("--dry-run") ||
  !process.env.LERTIVAINT_GRAFANA_AUDIT_RESTORE_POINT_EXPIRY_NOTIFY;

if (!existsSync(examplePath)) {
  console.error("[grafana-audit-restore-point-expiry] missing example");
  process.exit(1);
}

const event = JSON.parse(readFileSync(examplePath, "utf8"));
if (!event.restore_point_id || event.expires_in_hours == null) {
  console.error(
    "[grafana-audit-restore-point-expiry] example needs restore_point_id + expires_in_hours"
  );
  process.exit(1);
}

const webhookUrl = process.env.GRAFANA_AUDIT_RESTORE_POINT_EXPIRY_WEBHOOK_URL;
if (dryRun || !webhookUrl) {
  console.error(
    `[grafana-audit-restore-point-expiry] dry-run OK — rp=${event.restore_point_id} ttl=${event.expires_in_hours}h${webhookUrl ? "" : " (set GRAFANA_AUDIT_RESTORE_POINT_EXPIRY_WEBHOOK_URL)"}`
  );
  process.exit(0);
}

console.error(
  `[grafana-audit-restore-point-expiry] spike: restore point expiry notify for ${event.restore_point_id}`
);

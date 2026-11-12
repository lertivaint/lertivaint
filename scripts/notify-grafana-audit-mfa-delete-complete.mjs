#!/usr/bin/env node
import { existsSync, readFileSync } from "node:fs";

const examplePath = "docs/deploy/grafana-audit-mfa-delete-complete-notify.example.json";
const dryRun =
  process.argv.includes("--dry-run") ||
  !process.env.LERTIVAINT_GRAFANA_AUDIT_MFA_DELETE_COMPLETE_NOTIFY;

if (!existsSync(examplePath)) {
  console.error("[grafana-audit-mfa-delete-complete] missing example");
  process.exit(1);
}

const event = JSON.parse(readFileSync(examplePath, "utf8"));
if (!event.object_key || !event.delete_marker) {
  console.error("[grafana-audit-mfa-delete-complete] example needs object_key + delete_marker");
  process.exit(1);
}

const webhookUrl = process.env.GRAFANA_AUDIT_MFA_DELETE_WEBHOOK_URL;
if (dryRun || !webhookUrl) {
  console.error(
    `[grafana-audit-mfa-delete-complete] dry-run OK — key=${event.object_key} marker=${event.delete_marker}${webhookUrl ? "" : " (set GRAFANA_AUDIT_MFA_DELETE_WEBHOOK_URL)"}`
  );
  process.exit(0);
}

console.error(
  `[grafana-audit-mfa-delete-complete] spike: MFA delete complete for ${event.object_key}`
);

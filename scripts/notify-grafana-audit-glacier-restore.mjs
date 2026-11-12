#!/usr/bin/env node
import { existsSync, readFileSync } from "node:fs";

const examplePath = "docs/deploy/grafana-audit-glacier-restore-notify.example.json";
const dryRun =
  process.argv.includes("--dry-run") ||
  !process.env.LERTIVAINT_GRAFANA_AUDIT_GLACIER_RESTORE_NOTIFY;

if (!existsSync(examplePath)) {
  console.error("[grafana-audit-glacier-restore] missing example");
  process.exit(1);
}

const event = JSON.parse(readFileSync(examplePath, "utf8"));
if (!event.restore_tier || !event.object_key) {
  console.error("[grafana-audit-glacier-restore] example needs restore_tier + object_key");
  process.exit(1);
}

const webhookUrl = process.env.GRAFANA_AUDIT_RESTORE_WEBHOOK_URL;
if (dryRun || !webhookUrl) {
  console.error(
    `[grafana-audit-glacier-restore] dry-run OK — tier=${event.restore_tier} key=${event.object_key}${webhookUrl ? "" : " (set GRAFANA_AUDIT_RESTORE_WEBHOOK_URL)"}`
  );
  process.exit(0);
}

console.error(`[grafana-audit-glacier-restore] spike: restore notify ready for ${event.object_key}`);

#!/usr/bin/env node
import { existsSync, readFileSync } from "node:fs";

const examplePath = "docs/deploy/grafana-audit-worm-lock-complete-notify.example.json";
const dryRun =
  process.argv.includes("--dry-run") ||
  !process.env.LERTIVAINT_GRAFANA_AUDIT_WORM_LOCK_COMPLETE_NOTIFY;

if (!existsSync(examplePath)) {
  console.error("[grafana-audit-worm-lock-complete] missing example");
  process.exit(1);
}

const event = JSON.parse(readFileSync(examplePath, "utf8"));
if (!event.object_key || !event.retention_mode) {
  console.error("[grafana-audit-worm-lock-complete] example needs object_key + retention_mode");
  process.exit(1);
}

const webhookUrl = process.env.GRAFANA_AUDIT_WORM_WEBHOOK_URL;
if (dryRun || !webhookUrl) {
  console.error(
    `[grafana-audit-worm-lock-complete] dry-run OK — key=${event.object_key} mode=${event.retention_mode}${webhookUrl ? "" : " (set GRAFANA_AUDIT_WORM_WEBHOOK_URL)"}`
  );
  process.exit(0);
}

console.error(
  `[grafana-audit-worm-lock-complete] spike: WORM lock complete for ${event.object_key}`
);

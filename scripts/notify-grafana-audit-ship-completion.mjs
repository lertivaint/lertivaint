#!/usr/bin/env node
import { existsSync, readFileSync } from "node:fs";

const examplePath = "docs/deploy/grafana-audit-ship-completion-notify.example.json";
const dryRun =
  process.argv.includes("--dry-run") ||
  !process.env.LERTIVAINT_GRAFANA_AUDIT_SHIP_COMPLETION_NOTIFY;

if (!existsSync(examplePath)) {
  console.error("[grafana-audit-ship-completion] missing example");
  process.exit(1);
}

const event = JSON.parse(readFileSync(examplePath, "utf8"));
if (!event.object_key || !event.status) {
  console.error("[grafana-audit-ship-completion] example needs object_key + status");
  process.exit(1);
}

const webhookUrl = process.env.GRAFANA_AUDIT_SHIP_COMPLETION_WEBHOOK_URL;
if (dryRun || !webhookUrl) {
  console.error(
    `[grafana-audit-ship-completion] dry-run OK — key=${event.object_key} status=${event.status}${webhookUrl ? "" : " (set GRAFANA_AUDIT_SHIP_COMPLETION_WEBHOOK_URL)"}`
  );
  process.exit(0);
}

console.error(
  `[grafana-audit-ship-completion] spike: ship completion notify for ${event.object_key}`
);

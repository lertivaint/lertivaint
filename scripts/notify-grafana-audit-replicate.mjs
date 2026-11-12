#!/usr/bin/env node
import { existsSync, readFileSync } from "node:fs";

const examplePath = "docs/deploy/grafana-audit-replicate-notify.example.json";
const dryRun =
  process.argv.includes("--dry-run") ||
  !process.env.LERTIVAINT_GRAFANA_AUDIT_REPLICATE_NOTIFY;

if (!existsSync(examplePath)) {
  console.error("[grafana-audit-replicate] missing example");
  process.exit(1);
}

const event = JSON.parse(readFileSync(examplePath, "utf8"));
if (!event.destination_region || !event.object_key) {
  console.error("[grafana-audit-replicate] example needs destination_region + object_key");
  process.exit(1);
}

const webhookUrl = process.env.GRAFANA_AUDIT_REPLICATE_WEBHOOK_URL;
if (dryRun || !webhookUrl) {
  console.error(
    `[grafana-audit-replicate] dry-run OK — region=${event.destination_region} key=${event.object_key}${webhookUrl ? "" : " (set GRAFANA_AUDIT_REPLICATE_WEBHOOK_URL)"}`
  );
  process.exit(0);
}

console.error(
  `[grafana-audit-replicate] spike: replicate notify ready for ${event.object_key} → ${event.destination_region}`
);

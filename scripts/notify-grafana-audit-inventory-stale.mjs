#!/usr/bin/env node
import { existsSync, readFileSync } from "node:fs";

const examplePath = "docs/deploy/grafana-audit-inventory-stale-notify.example.json";
const dryRun =
  process.argv.includes("--dry-run") ||
  !process.env.LERTIVAINT_GRAFANA_AUDIT_INVENTORY_STALE_NOTIFY;

if (!existsSync(examplePath)) {
  console.error("[grafana-audit-inventory-stale] missing example");
  process.exit(1);
}

const event = JSON.parse(readFileSync(examplePath, "utf8"));
if (!event.manifest_key || event.stale_hours == null) {
  console.error("[grafana-audit-inventory-stale] example needs manifest_key + stale_hours");
  process.exit(1);
}

const webhookUrl = process.env.GRAFANA_AUDIT_INVENTORY_STALE_WEBHOOK_URL;
if (dryRun || !webhookUrl) {
  console.error(
    `[grafana-audit-inventory-stale] dry-run OK — manifest=${event.manifest_key} stale=${event.stale_hours}h${webhookUrl ? "" : " (set GRAFANA_AUDIT_INVENTORY_STALE_WEBHOOK_URL)"}`
  );
  process.exit(0);
}

console.error(
  `[grafana-audit-inventory-stale] spike: inventory stale notify for ${event.manifest_key}`
);

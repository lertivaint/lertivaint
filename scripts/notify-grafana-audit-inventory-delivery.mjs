#!/usr/bin/env node
import { existsSync, readFileSync } from "node:fs";

const examplePath = "docs/deploy/grafana-audit-inventory-delivery-notify.example.json";
const dryRun =
  process.argv.includes("--dry-run") ||
  !process.env.LERTIVAINT_GRAFANA_AUDIT_INVENTORY_DELIVERY_NOTIFY;

if (!existsSync(examplePath)) {
  console.error("[grafana-audit-inventory-delivery] missing example");
  process.exit(1);
}

const event = JSON.parse(readFileSync(examplePath, "utf8"));
if (!event.inventory_id || !event.bucket) {
  console.error("[grafana-audit-inventory-delivery] example needs inventory_id + bucket");
  process.exit(1);
}

const webhookUrl = process.env.GRAFANA_AUDIT_INVENTORY_WEBHOOK_URL;
if (dryRun || !webhookUrl) {
  console.error(
    `[grafana-audit-inventory-delivery] dry-run OK — inventory=${event.inventory_id} bucket=${event.bucket}${webhookUrl ? "" : " (set GRAFANA_AUDIT_INVENTORY_WEBHOOK_URL)"}`
  );
  process.exit(0);
}

console.error(
  `[grafana-audit-inventory-delivery] spike: inventory delivery notify for ${event.bucket}`
);

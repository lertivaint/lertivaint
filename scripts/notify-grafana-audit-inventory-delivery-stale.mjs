#!/usr/bin/env node
import { existsSync, readFileSync } from "node:fs";

const examplePath = "docs/deploy/grafana-audit-inventory-delivery-stale-notify.example.json";
const dryRun =
  process.argv.includes("--dry-run") ||
  !process.env.LERTIVAINT_GRAFANA_AUDIT_INVENTORY_DELIVERY_STALE_NOTIFY;

if (!existsSync(examplePath)) {
  console.error("[grafana-audit-inventory-delivery-stale] missing example");
  process.exit(1);
}

const event = JSON.parse(readFileSync(examplePath, "utf8"));
if (!event.inventory_id || event.stale_hours == null) {
  console.error("[grafana-audit-inventory-delivery-stale] example needs inventory_id + stale_hours");
  process.exit(1);
}

const webhookUrl = process.env.GRAFANA_AUDIT_INVENTORY_DELIVERY_STALE_WEBHOOK_URL;
if (dryRun || !webhookUrl) {
  console.error(
    `[grafana-audit-inventory-delivery-stale] dry-run OK — inventory=${event.inventory_id} stale=${event.stale_hours}h${webhookUrl ? "" : " (set GRAFANA_AUDIT_INVENTORY_DELIVERY_STALE_WEBHOOK_URL)"}`
  );
  process.exit(0);
}

console.error(
  `[grafana-audit-inventory-delivery-stale] spike: inventory delivery stale notify for ${event.inventory_id}`
);

#!/usr/bin/env node
import { existsSync, readFileSync } from "node:fs";

const bridge = readFileSync(
  "crates/lertiva-bridge/src/grafana_audit_inventory_delivery_stale_notify.rs",
  "utf8"
);
if (!bridge.includes("grafana_audit_inventory_delivery_stale_notify_enabled")) {
  console.error("[verify-grafana-audit-inventory-delivery-stale] bridge missing");
  process.exit(1);
}

if (!existsSync("scripts/notify-grafana-audit-inventory-delivery-stale.mjs")) {
  console.error("[verify-grafana-audit-inventory-delivery-stale] notify script missing");
  process.exit(1);
}

if (!existsSync("docs/deploy/grafana-audit-inventory-delivery-stale-notify.example.json")) {
  console.error("[verify-grafana-audit-inventory-delivery-stale] example missing");
  process.exit(1);
}

console.log("[verify-grafana-audit-inventory-delivery-stale] OK");

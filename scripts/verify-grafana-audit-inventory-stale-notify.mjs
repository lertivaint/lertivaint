#!/usr/bin/env node
import { existsSync, readFileSync } from "node:fs";

for (const p of [
  "docs/deploy/grafana-audit-inventory-stale-notify.md",
  "docs/deploy/grafana-audit-inventory-stale-notify.example.json",
  "scripts/notify-grafana-audit-inventory-stale.mjs",
]) {
  if (!existsSync(p)) {
    console.error(`[verify-grafana-audit-inventory-stale-notify] missing ${p}`);
    process.exit(1);
  }
}

const bridge = readFileSync(
  "crates/lertiva-bridge/src/grafana_audit_inventory_stale_notify.rs",
  "utf8"
);
if (!bridge.includes("grafana_audit_inventory_stale_notify_enabled")) {
  console.error("[verify-grafana-audit-inventory-stale-notify] bridge module incomplete");
  process.exit(1);
}

console.log("[verify-grafana-audit-inventory-stale-notify] OK");

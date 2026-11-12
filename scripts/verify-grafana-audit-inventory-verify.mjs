#!/usr/bin/env node
import { existsSync, readFileSync } from "node:fs";

for (const p of [
  "docs/deploy/grafana-audit-inventory-verify.md",
  "docs/deploy/grafana-audit-inventory-verify.example.json",
  "scripts/run-grafana-audit-inventory-verify.mjs",
]) {
  if (!existsSync(p)) {
    console.error(`[verify-grafana-audit-inventory-verify] missing ${p}`);
    process.exit(1);
  }
}

const bridge = readFileSync("crates/lertiva-bridge/src/grafana_audit_inventory_verify.rs", "utf8");
if (!bridge.includes("grafana_audit_inventory_verify_enabled")) {
  console.error("[verify-grafana-audit-inventory-verify] bridge module incomplete");
  process.exit(1);
}

console.log("[verify-grafana-audit-inventory-verify] OK");

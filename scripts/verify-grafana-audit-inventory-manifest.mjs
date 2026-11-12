#!/usr/bin/env node
import { existsSync, readFileSync } from "node:fs";

for (const p of [
  "scripts/manifest-grafana-audit-inventory.mjs",
  "docs/deploy/grafana-audit-inventory-manifest.md",
  "docs/deploy/grafana-audit-inventory-manifest.example.json",
]) {
  if (!existsSync(p)) {
    console.error(`[grafana-audit-inventory] missing ${p}`);
    process.exit(1);
  }
}

const script = readFileSync("scripts/manifest-grafana-audit-inventory.mjs", "utf8");
if (!script.includes("LERTIVAINT_GRAFANA_AUDIT_INVENTORY_MANIFEST")) {
  console.error("[grafana-audit-inventory] script must gate on env");
  process.exit(1);
}

console.log("[grafana-audit-inventory] OK");

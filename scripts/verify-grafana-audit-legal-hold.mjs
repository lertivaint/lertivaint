#!/usr/bin/env node
import { existsSync, readFileSync } from "node:fs";

for (const p of [
  "scripts/apply-grafana-audit-legal-hold.mjs",
  "docs/deploy/grafana-audit-legal-hold.md",
  "docs/deploy/grafana-audit-legal-hold.example.json",
]) {
  if (!existsSync(p)) {
    console.error(`[grafana-audit-legal-hold] missing ${p}`);
    process.exit(1);
  }
}

const script = readFileSync("scripts/apply-grafana-audit-legal-hold.mjs", "utf8");
if (!script.includes("LERTIVAINT_GRAFANA_AUDIT_LEGAL_HOLD")) {
  console.error("[grafana-audit-legal-hold] script must gate on env");
  process.exit(1);
}

console.log("[grafana-audit-legal-hold] OK");

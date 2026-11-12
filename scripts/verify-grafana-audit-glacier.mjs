#!/usr/bin/env node
import { existsSync, readFileSync } from "node:fs";

for (const p of [
  "scripts/transition-grafana-audit-glacier.mjs",
  "docs/deploy/grafana-audit-glacier-transition.md",
  "docs/deploy/grafana-audit-glacier-policy.example.json",
]) {
  if (!existsSync(p)) {
    console.error(`[grafana-audit-glacier] missing ${p}`);
    process.exit(1);
  }
}

const script = readFileSync("scripts/transition-grafana-audit-glacier.mjs", "utf8");
if (!script.includes("LERTIVAINT_GRAFANA_AUDIT_GLACIER_TRANSITION")) {
  console.error("[grafana-audit-glacier] script must gate on env");
  process.exit(1);
}

console.log("[grafana-audit-glacier] OK");

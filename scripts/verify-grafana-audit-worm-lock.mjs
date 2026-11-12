#!/usr/bin/env node
import { existsSync, readFileSync } from "node:fs";

for (const p of [
  "scripts/apply-grafana-audit-worm-lock.mjs",
  "docs/deploy/grafana-audit-worm-lock.md",
  "docs/deploy/grafana-audit-worm-lock.example.json",
]) {
  if (!existsSync(p)) {
    console.error(`[grafana-audit-worm] missing ${p}`);
    process.exit(1);
  }
}

const script = readFileSync("scripts/apply-grafana-audit-worm-lock.mjs", "utf8");
if (!script.includes("LERTIVAINT_GRAFANA_AUDIT_WORM_LOCK")) {
  console.error("[grafana-audit-worm] script must gate on env");
  process.exit(1);
}

console.log("[grafana-audit-worm] OK");

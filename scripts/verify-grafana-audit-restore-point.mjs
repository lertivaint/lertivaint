#!/usr/bin/env node
import { existsSync, readFileSync } from "node:fs";

for (const p of [
  "scripts/apply-grafana-audit-restore-point.mjs",
  "docs/deploy/grafana-audit-restore-point.md",
  "docs/deploy/grafana-audit-restore-point.example.json",
]) {
  if (!existsSync(p)) {
    console.error(`[grafana-audit-restore] missing ${p}`);
    process.exit(1);
  }
}

const script = readFileSync("scripts/apply-grafana-audit-restore-point.mjs", "utf8");
if (!script.includes("LERTIVAINT_GRAFANA_AUDIT_RESTORE_POINT")) {
  console.error("[grafana-audit-restore] script must gate on env");
  process.exit(1);
}

console.log("[grafana-audit-restore] OK");

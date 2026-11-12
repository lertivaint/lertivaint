#!/usr/bin/env node
import { existsSync, readFileSync } from "node:fs";

for (const p of [
  "scripts/version-grafana-audit-object.mjs",
  "docs/deploy/grafana-audit-object-version.md",
  "docs/deploy/grafana-audit-version-manifest.example.json",
]) {
  if (!existsSync(p)) {
    console.error(`[grafana-audit-version] missing ${p}`);
    process.exit(1);
  }
}

const script = readFileSync("scripts/version-grafana-audit-object.mjs", "utf8");
if (!script.includes("LERTIVAINT_GRAFANA_AUDIT_OBJECT_VERSION")) {
  console.error("[grafana-audit-version] script must gate on env");
  process.exit(1);
}

console.log("[grafana-audit-version] OK");

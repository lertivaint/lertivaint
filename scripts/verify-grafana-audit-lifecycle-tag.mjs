#!/usr/bin/env node
import { existsSync, readFileSync } from "node:fs";

for (const p of [
  "scripts/tag-grafana-audit-lifecycle.mjs",
  "docs/deploy/grafana-audit-lifecycle-tag.md",
  "docs/deploy/grafana-audit-lifecycle-tags.example.json",
]) {
  if (!existsSync(p)) {
    console.error(`[grafana-audit-lifecycle] missing ${p}`);
    process.exit(1);
  }
}

const script = readFileSync("scripts/tag-grafana-audit-lifecycle.mjs", "utf8");
if (!script.includes("LERTIVAINT_GRAFANA_AUDIT_LIFECYCLE_TAG")) {
  console.error("[grafana-audit-lifecycle] tag script must gate on env");
  process.exit(1);
}

console.log("[grafana-audit-lifecycle] OK");

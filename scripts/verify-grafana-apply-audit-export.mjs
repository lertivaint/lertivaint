#!/usr/bin/env node
import { existsSync, readFileSync } from "node:fs";

for (const p of [
  "docs/deploy/grafana-apply-audit-export.md",
  "docs/grafana/apply-audit.example.jsonl",
  "scripts/export-grafana-apply-audit.mjs",
]) {
  if (!existsSync(p)) {
    console.error(`[grafana-audit] missing ${p}`);
    process.exit(1);
  }
}

const apply = readFileSync("scripts/apply-grafana-contact.mjs", "utf8");
if (!apply.includes("LERTIVAINT_GRAFANA_APPLY_AUDIT_EXPORT")) {
  console.error("[grafana-audit] apply script must support audit export");
  process.exit(1);
}

console.log("[grafana-audit] OK");

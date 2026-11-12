#!/usr/bin/env node
import { existsSync, readFileSync } from "node:fs";

for (const p of [
  "scripts/apply-grafana-audit-replication-lock.mjs",
  "docs/deploy/grafana-audit-replication-lock.md",
  "docs/deploy/grafana-audit-replication-lock.example.json",
]) {
  if (!existsSync(p)) {
    console.error(`[grafana-audit-replication] missing ${p}`);
    process.exit(1);
  }
}

const script = readFileSync("scripts/apply-grafana-audit-replication-lock.mjs", "utf8");
if (!script.includes("LERTIVAINT_GRAFANA_AUDIT_REPLICATION_LOCK")) {
  console.error("[grafana-audit-replication] script must gate on env");
  process.exit(1);
}

console.log("[grafana-audit-replication] OK");

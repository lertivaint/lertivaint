#!/usr/bin/env node
import { existsSync, readFileSync } from "node:fs";

for (const p of [
  "scripts/apply-grafana-audit-bucket-policy-lock.mjs",
  "docs/deploy/grafana-audit-bucket-policy-lock.md",
  "docs/deploy/grafana-audit-bucket-policy-lock.example.json",
]) {
  if (!existsSync(p)) {
    console.error(`[grafana-audit-bucket-policy] missing ${p}`);
    process.exit(1);
  }
}

const script = readFileSync("scripts/apply-grafana-audit-bucket-policy-lock.mjs", "utf8");
if (!script.includes("LERTIVAINT_GRAFANA_AUDIT_BUCKET_POLICY_LOCK")) {
  console.error("[grafana-audit-bucket-policy] script must gate on env");
  process.exit(1);
}

console.log("[grafana-audit-bucket-policy] OK");

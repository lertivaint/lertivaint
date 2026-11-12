#!/usr/bin/env node
import { existsSync, readFileSync } from "node:fs";

for (const p of [
  "scripts/apply-grafana-audit-mfa-delete-lock.mjs",
  "docs/deploy/grafana-audit-mfa-delete-lock.md",
  "docs/deploy/grafana-audit-mfa-delete-lock.example.json",
]) {
  if (!existsSync(p)) {
    console.error(`[grafana-audit-mfa-delete] missing ${p}`);
    process.exit(1);
  }
}

const script = readFileSync("scripts/apply-grafana-audit-mfa-delete-lock.mjs", "utf8");
if (!script.includes("LERTIVAINT_GRAFANA_AUDIT_MFA_DELETE_LOCK")) {
  console.error("[grafana-audit-mfa-delete] script must gate on env");
  process.exit(1);
}

console.log("[grafana-audit-mfa-delete] OK");

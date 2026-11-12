#!/usr/bin/env node
import { existsSync, readFileSync } from "node:fs";

const paths = [
  "docs/deploy/grafana-audit-encryption-default.md",
  "docs/deploy/grafana-audit-encryption-default.example.json",
  "scripts/apply-grafana-audit-encryption-default.mjs",
];

for (const p of paths) {
  if (!existsSync(p)) {
    console.error(`[verify-grafana-audit-encryption] missing ${p}`);
    process.exit(1);
  }
}

const bridge = readFileSync("crates/lertiva-bridge/src/grafana_audit_encryption.rs", "utf8");
if (!bridge.includes("grafana_audit_encryption_default_enabled")) {
  console.error("[verify-grafana-audit-encryption] bridge module incomplete");
  process.exit(1);
}

console.log("[verify-grafana-audit-encryption] OK");

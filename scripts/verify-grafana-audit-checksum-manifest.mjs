#!/usr/bin/env node
import { existsSync, readFileSync } from "node:fs";

for (const p of [
  "docs/deploy/grafana-audit-checksum-manifest.md",
  "docs/deploy/grafana-audit-checksum-manifest.example.json",
  "scripts/manifest-grafana-audit-checksum.mjs",
]) {
  if (!existsSync(p)) {
    console.error(`[verify-grafana-audit-checksum] missing ${p}`);
    process.exit(1);
  }
}

const bridge = readFileSync("crates/lertiva-bridge/src/grafana_audit_checksum.rs", "utf8");
if (!bridge.includes("grafana_audit_checksum_manifest_enabled")) {
  console.error("[verify-grafana-audit-checksum] bridge module incomplete");
  process.exit(1);
}

console.log("[verify-grafana-audit-checksum] OK");

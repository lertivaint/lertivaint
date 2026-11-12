#!/usr/bin/env node
import { existsSync, readFileSync } from "node:fs";

for (const p of [
  "docs/deploy/grafana-audit-checksum-manifest-notify.md",
  "docs/deploy/grafana-audit-checksum-manifest-notify.example.json",
  "scripts/notify-grafana-audit-checksum-manifest.mjs",
]) {
  if (!existsSync(p)) {
    console.error(`[verify-grafana-audit-checksum-manifest] missing ${p}`);
    process.exit(1);
  }
}

const bridge = readFileSync(
  "crates/lertiva-bridge/src/grafana_audit_checksum_manifest_notify.rs",
  "utf8"
);
if (!bridge.includes("grafana_audit_checksum_manifest_notify_enabled")) {
  console.error("[verify-grafana-audit-checksum-manifest] bridge module incomplete");
  process.exit(1);
}

console.log("[verify-grafana-audit-checksum-manifest] OK");

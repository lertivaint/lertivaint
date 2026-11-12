#!/usr/bin/env node
import { existsSync, readFileSync } from "node:fs";

const bridge = readFileSync(
  "crates/lertiva-bridge/src/grafana_audit_checksum_manifest_stale_notify.rs",
  "utf8"
);
if (!bridge.includes("grafana_audit_checksum_manifest_stale_notify_enabled")) {
  console.error("[verify-grafana-audit-checksum-manifest-stale] bridge missing");
  process.exit(1);
}

if (!existsSync("scripts/notify-grafana-audit-checksum-manifest-stale.mjs")) {
  console.error("[verify-grafana-audit-checksum-manifest-stale] notify script missing");
  process.exit(1);
}

if (!existsSync("docs/deploy/grafana-audit-checksum-manifest-stale-notify.example.json")) {
  console.error("[verify-grafana-audit-checksum-manifest-stale] example missing");
  process.exit(1);
}

console.log("[verify-grafana-audit-checksum-manifest-stale] OK");

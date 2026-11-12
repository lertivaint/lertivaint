#!/usr/bin/env node
import { existsSync, readFileSync } from "node:fs";

const bridge = readFileSync(
  "crates/lertiva-bridge/src/grafana_audit_glacier_archive_stale_notify.rs",
  "utf8"
);
if (!bridge.includes("grafana_audit_glacier_archive_stale_notify_enabled")) {
  console.error("[verify-grafana-audit-glacier-archive-stale] bridge missing");
  process.exit(1);
}

if (!existsSync("scripts/notify-grafana-audit-glacier-archive-stale.mjs")) {
  console.error("[verify-grafana-audit-glacier-archive-stale] notify script missing");
  process.exit(1);
}

if (!existsSync("docs/deploy/grafana-audit-glacier-archive-stale-notify.example.json")) {
  console.error("[verify-grafana-audit-glacier-archive-stale] example missing");
  process.exit(1);
}

console.log("[verify-grafana-audit-glacier-archive-stale] OK");

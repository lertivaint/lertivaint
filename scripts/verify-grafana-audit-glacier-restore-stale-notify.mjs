#!/usr/bin/env node
import { existsSync, readFileSync } from "node:fs";

const bridge = readFileSync(
  "crates/lertiva-bridge/src/grafana_audit_glacier_restore_stale_notify.rs",
  "utf8"
);
if (!bridge.includes("grafana_audit_glacier_restore_stale_notify_enabled")) {
  console.error("[verify-grafana-audit-glacier-restore-stale] bridge missing");
  process.exit(1);
}

if (!existsSync("scripts/notify-grafana-audit-glacier-restore-stale.mjs")) {
  console.error("[verify-grafana-audit-glacier-restore-stale] notify script missing");
  process.exit(1);
}

if (!existsSync("docs/deploy/grafana-audit-glacier-restore-stale-notify.example.json")) {
  console.error("[verify-grafana-audit-glacier-restore-stale] example missing");
  process.exit(1);
}

console.log("[verify-grafana-audit-glacier-restore-stale] OK");

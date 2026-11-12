#!/usr/bin/env node
import { existsSync, readFileSync } from "node:fs";

const bridge = readFileSync(
  "crates/lertiva-bridge/src/grafana_audit_restore_point_expiry_stale_notify.rs",
  "utf8"
);
if (!bridge.includes("grafana_audit_restore_point_expiry_stale_notify_enabled")) {
  console.error("[verify-grafana-audit-restore-point-expiry-stale] bridge missing");
  process.exit(1);
}

if (!existsSync("scripts/notify-grafana-audit-restore-point-expiry-stale.mjs")) {
  console.error("[verify-grafana-audit-restore-point-expiry-stale] notify script missing");
  process.exit(1);
}

if (!existsSync("docs/deploy/grafana-audit-restore-point-expiry-stale-notify.example.json")) {
  console.error("[verify-grafana-audit-restore-point-expiry-stale] example missing");
  process.exit(1);
}

console.log("[verify-grafana-audit-restore-point-expiry-stale] OK");

#!/usr/bin/env node
import { existsSync } from "node:fs";

if (!existsSync("crates/lertiva-bridge/src/grafana_audit_access_log_ship_stale_notify.rs")) {
  console.error("[verify-grafana-audit-access-log-ship-stale] bridge missing");
  process.exit(1);
}

if (!existsSync("scripts/notify-grafana-audit-access-log-ship-stale.mjs")) {
  console.error("[verify-grafana-audit-access-log-ship-stale] notify script missing");
  process.exit(1);
}

if (!existsSync("docs/deploy/grafana-audit-access-log-ship-stale-notify.example.json")) {
  console.error("[verify-grafana-audit-access-log-ship-stale] example missing");
  process.exit(1);
}

console.log("[verify-grafana-audit-access-log-ship-stale] OK");

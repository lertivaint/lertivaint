#!/usr/bin/env node
import { existsSync } from "node:fs";

if (
  !existsSync("crates/lertiva-bridge/src/grafana_audit_access_log_gap_stale_notify.rs")
) {
  console.error("[verify-grafana-audit-access-log-gap-stale] bridge missing");
  process.exit(1);
}

if (!existsSync("scripts/notify-grafana-audit-access-log-gap-stale.mjs")) {
  console.error("[verify-grafana-audit-access-log-gap-stale] notify script missing");
  process.exit(1);
}

if (!existsSync("docs/deploy/grafana-audit-access-log-gap-stale-notify.example.json")) {
  console.error("[verify-grafana-audit-access-log-gap-stale] example missing");
  process.exit(1);
}

console.log("[verify-grafana-audit-access-log-gap-stale] OK");

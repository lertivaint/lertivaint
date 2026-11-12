#!/usr/bin/env node
import { existsSync } from "node:fs";

if (!existsSync("crates/lertiva-bridge/src/grafana_audit_replicate_notify_stale_notify.rs")) {
  console.error("[verify-grafana-audit-replicate-notify-stale] bridge missing");
  process.exit(1);
}

if (!existsSync("scripts/notify-grafana-audit-replicate-notify-stale.mjs")) {
  console.error("[verify-grafana-audit-replicate-notify-stale] notify script missing");
  process.exit(1);
}

if (!existsSync("docs/deploy/grafana-audit-replicate-notify-stale-notify.example.json")) {
  console.error("[verify-grafana-audit-replicate-notify-stale] example missing");
  process.exit(1);
}

console.log("[verify-grafana-audit-replicate-notify-stale] OK");

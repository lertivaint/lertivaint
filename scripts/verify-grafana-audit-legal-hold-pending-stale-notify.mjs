#!/usr/bin/env node
import { existsSync, readFileSync } from "node:fs";

const bridge = readFileSync("crates/lertiva-bridge/src/lib.rs", "utf8");
if (!bridge.includes("grafana_audit_legal_hold_pending_stale_notify")) {
  console.error("[verify-grafana-audit-legal-hold-pending-stale] bridge missing");
  process.exit(1);
}

if (!existsSync("scripts/notify-grafana-audit-legal-hold-pending-stale.mjs")) {
  console.error("[verify-grafana-audit-legal-hold-pending-stale] notify script missing");
  process.exit(1);
}

if (!existsSync("docs/deploy/grafana-audit-legal-hold-pending-stale-notify.example.json")) {
  console.error("[verify-grafana-audit-legal-hold-pending-stale] example missing");
  process.exit(1);
}

console.log("[verify-grafana-audit-legal-hold-pending-stale] OK");

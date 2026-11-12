#!/usr/bin/env node
import { existsSync, readFileSync } from "node:fs";

const bridge = readFileSync(
  "crates/lertiva-bridge/src/grafana_audit_mfa_delete_pending_notify.rs",
  "utf8"
);
if (!bridge.includes("grafana_audit_mfa_delete_pending_notify_enabled")) {
  console.error("[verify-grafana-audit-mfa-delete-pending] bridge missing");
  process.exit(1);
}

if (!existsSync("scripts/notify-grafana-audit-mfa-delete-pending.mjs")) {
  console.error("[verify-grafana-audit-mfa-delete-pending] notify script missing");
  process.exit(1);
}

if (!existsSync("docs/deploy/grafana-audit-mfa-delete-pending-notify.example.json")) {
  console.error("[verify-grafana-audit-mfa-delete-pending] example missing");
  process.exit(1);
}

console.log("[verify-grafana-audit-mfa-delete-pending] OK");

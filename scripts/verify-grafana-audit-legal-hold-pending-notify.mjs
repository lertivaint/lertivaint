#!/usr/bin/env node
import { existsSync, readFileSync } from "node:fs";

for (const p of [
  "docs/deploy/grafana-audit-legal-hold-pending-notify.md",
  "docs/deploy/grafana-audit-legal-hold-pending-notify.example.json",
  "scripts/notify-grafana-audit-legal-hold-pending.mjs",
]) {
  if (!existsSync(p)) {
    console.error(`[verify-grafana-audit-legal-hold-pending-notify] missing ${p}`);
    process.exit(1);
  }
}

const bridge = readFileSync(
  "crates/lertiva-bridge/src/grafana_audit_legal_hold_pending_notify.rs",
  "utf8"
);
if (!bridge.includes("grafana_audit_legal_hold_pending_notify_enabled")) {
  console.error("[verify-grafana-audit-legal-hold-pending-notify] bridge module incomplete");
  process.exit(1);
}

console.log("[verify-grafana-audit-legal-hold-pending-notify] OK");

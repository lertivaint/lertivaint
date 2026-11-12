#!/usr/bin/env node
import { existsSync, readFileSync } from "node:fs";

for (const p of [
  "docs/deploy/grafana-audit-mfa-delete-complete-notify.md",
  "docs/deploy/grafana-audit-mfa-delete-complete-notify.example.json",
  "scripts/notify-grafana-audit-mfa-delete-complete.mjs",
]) {
  if (!existsSync(p)) {
    console.error(`[verify-grafana-audit-mfa-delete-complete] missing ${p}`);
    process.exit(1);
  }
}

const bridge = readFileSync(
  "crates/lertiva-bridge/src/grafana_audit_mfa_delete_complete_notify.rs",
  "utf8"
);
if (!bridge.includes("grafana_audit_mfa_delete_complete_notify_enabled")) {
  console.error("[verify-grafana-audit-mfa-delete-complete] bridge module incomplete");
  process.exit(1);
}

console.log("[verify-grafana-audit-mfa-delete-complete] OK");

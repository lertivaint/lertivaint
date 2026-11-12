#!/usr/bin/env node
import { existsSync, readFileSync } from "node:fs";

for (const p of [
  "docs/deploy/grafana-audit-restore-point-expiry-notify.md",
  "docs/deploy/grafana-audit-restore-point-expiry-notify.example.json",
  "scripts/notify-grafana-audit-restore-point-expiry.mjs",
]) {
  if (!existsSync(p)) {
    console.error(`[verify-grafana-audit-restore-point-expiry-notify] missing ${p}`);
    process.exit(1);
  }
}

const bridge = readFileSync(
  "crates/lertiva-bridge/src/grafana_audit_restore_point_expiry_notify.rs",
  "utf8"
);
if (!bridge.includes("grafana_audit_restore_point_expiry_notify_enabled")) {
  console.error("[verify-grafana-audit-restore-point-expiry-notify] bridge module incomplete");
  process.exit(1);
}

console.log("[verify-grafana-audit-restore-point-expiry-notify] OK");

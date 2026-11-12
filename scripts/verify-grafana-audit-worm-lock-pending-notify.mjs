#!/usr/bin/env node
import { existsSync, readFileSync } from "node:fs";

for (const p of [
  "docs/deploy/grafana-audit-worm-lock-pending-notify.md",
  "docs/deploy/grafana-audit-worm-lock-pending-notify.example.json",
  "scripts/notify-grafana-audit-worm-lock-pending.mjs",
]) {
  if (!existsSync(p)) {
    console.error(`[verify-grafana-audit-worm-lock-pending-notify] missing ${p}`);
    process.exit(1);
  }
}

const bridge = readFileSync(
  "crates/lertiva-bridge/src/grafana_audit_worm_lock_pending_notify.rs",
  "utf8"
);
if (!bridge.includes("grafana_audit_worm_lock_pending_notify_enabled")) {
  console.error("[verify-grafana-audit-worm-lock-pending-notify] bridge module incomplete");
  process.exit(1);
}

console.log("[verify-grafana-audit-worm-lock-pending-notify] OK");

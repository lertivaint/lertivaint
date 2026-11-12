#!/usr/bin/env node
import { existsSync, readFileSync } from "node:fs";

for (const p of [
  "docs/deploy/grafana-audit-worm-lock-complete-notify.md",
  "docs/deploy/grafana-audit-worm-lock-complete-notify.example.json",
  "scripts/notify-grafana-audit-worm-lock-complete.mjs",
]) {
  if (!existsSync(p)) {
    console.error(`[verify-grafana-audit-worm-lock-complete] missing ${p}`);
    process.exit(1);
  }
}

const bridge = readFileSync(
  "crates/lertiva-bridge/src/grafana_audit_worm_lock_complete_notify.rs",
  "utf8"
);
if (!bridge.includes("grafana_audit_worm_lock_complete_notify_enabled")) {
  console.error("[verify-grafana-audit-worm-lock-complete] bridge module incomplete");
  process.exit(1);
}

console.log("[verify-grafana-audit-worm-lock-complete] OK");

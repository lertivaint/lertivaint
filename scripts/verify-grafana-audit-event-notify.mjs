#!/usr/bin/env node
import { existsSync, readFileSync } from "node:fs";

for (const p of [
  "docs/deploy/grafana-audit-event-notify.md",
  "docs/deploy/grafana-audit-event-notify.example.json",
  "scripts/notify-grafana-audit-event.mjs",
]) {
  if (!existsSync(p)) {
    console.error(`[verify-grafana-audit-event] missing ${p}`);
    process.exit(1);
  }
}

const bridge = readFileSync("crates/lertiva-bridge/src/grafana_audit_event_notify.rs", "utf8");
if (!bridge.includes("grafana_audit_event_notify_enabled")) {
  console.error("[verify-grafana-audit-event] bridge module incomplete");
  process.exit(1);
}

console.log("[verify-grafana-audit-event] OK");

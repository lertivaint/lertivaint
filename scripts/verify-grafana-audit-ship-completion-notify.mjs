#!/usr/bin/env node
import { existsSync, readFileSync } from "node:fs";

for (const p of [
  "docs/deploy/grafana-audit-ship-completion-notify.md",
  "docs/deploy/grafana-audit-ship-completion-notify.example.json",
  "scripts/notify-grafana-audit-ship-completion.mjs",
]) {
  if (!existsSync(p)) {
    console.error(`[verify-grafana-audit-ship-completion-notify] missing ${p}`);
    process.exit(1);
  }
}

const bridge = readFileSync(
  "crates/lertiva-bridge/src/grafana_audit_ship_completion_notify.rs",
  "utf8"
);
if (!bridge.includes("grafana_audit_ship_completion_notify_enabled")) {
  console.error("[verify-grafana-audit-ship-completion-notify] bridge module incomplete");
  process.exit(1);
}

console.log("[verify-grafana-audit-ship-completion-notify] OK");

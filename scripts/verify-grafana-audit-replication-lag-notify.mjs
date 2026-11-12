#!/usr/bin/env node
import { existsSync, readFileSync } from "node:fs";

for (const p of [
  "docs/deploy/grafana-audit-replication-lag-notify.md",
  "docs/deploy/grafana-audit-replication-lag-notify.example.json",
  "scripts/notify-grafana-audit-replication-lag.mjs",
]) {
  if (!existsSync(p)) {
    console.error(`[verify-grafana-audit-replication-lag-notify] missing ${p}`);
    process.exit(1);
  }
}

const bridge = readFileSync(
  "crates/lertiva-bridge/src/grafana_audit_replication_lag_notify.rs",
  "utf8"
);
if (!bridge.includes("grafana_audit_replication_lag_notify_enabled")) {
  console.error("[verify-grafana-audit-replication-lag-notify] bridge module incomplete");
  process.exit(1);
}

console.log("[verify-grafana-audit-replication-lag-notify] OK");

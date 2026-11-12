#!/usr/bin/env node
import { existsSync, readFileSync } from "node:fs";

for (const p of [
  "docs/deploy/grafana-audit-access-log-ship.md",
  "docs/deploy/grafana-audit-access-log-ship.example.json",
  "scripts/ship-grafana-audit-access-log.mjs",
]) {
  if (!existsSync(p)) {
    console.error(`[verify-grafana-audit-access-log] missing ${p}`);
    process.exit(1);
  }
}

const bridge = readFileSync("crates/lertiva-bridge/src/grafana_audit_access_log.rs", "utf8");
if (!bridge.includes("grafana_audit_access_log_ship_enabled")) {
  console.error("[verify-grafana-audit-access-log] bridge module incomplete");
  process.exit(1);
}

console.log("[verify-grafana-audit-access-log] OK");

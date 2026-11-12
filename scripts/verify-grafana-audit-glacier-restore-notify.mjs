#!/usr/bin/env node
import { existsSync, readFileSync } from "node:fs";

for (const p of [
  "docs/deploy/grafana-audit-glacier-restore-notify.md",
  "docs/deploy/grafana-audit-glacier-restore-notify.example.json",
  "scripts/notify-grafana-audit-glacier-restore.mjs",
]) {
  if (!existsSync(p)) {
    console.error(`[verify-grafana-audit-glacier-restore] missing ${p}`);
    process.exit(1);
  }
}

const bridge = readFileSync(
  "crates/lertiva-bridge/src/grafana_audit_glacier_restore_notify.rs",
  "utf8"
);
if (!bridge.includes("grafana_audit_glacier_restore_notify_enabled")) {
  console.error("[verify-grafana-audit-glacier-restore] bridge module incomplete");
  process.exit(1);
}

console.log("[verify-grafana-audit-glacier-restore] OK");

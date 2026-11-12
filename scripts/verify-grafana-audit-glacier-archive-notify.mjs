#!/usr/bin/env node
import { existsSync, readFileSync } from "node:fs";

for (const p of [
  "docs/deploy/grafana-audit-glacier-archive-notify.md",
  "docs/deploy/grafana-audit-glacier-archive-notify.example.json",
  "scripts/notify-grafana-audit-glacier-archive.mjs",
]) {
  if (!existsSync(p)) {
    console.error(`[verify-grafana-audit-glacier-archive-notify] missing ${p}`);
    process.exit(1);
  }
}

const bridge = readFileSync(
  "crates/lertiva-bridge/src/grafana_audit_glacier_archive_notify.rs",
  "utf8"
);
if (!bridge.includes("grafana_audit_glacier_archive_notify_enabled")) {
  console.error("[verify-grafana-audit-glacier-archive-notify] bridge module incomplete");
  process.exit(1);
}

console.log("[verify-grafana-audit-glacier-archive-notify] OK");

#!/usr/bin/env node
import { existsSync, readFileSync } from "node:fs";

for (const p of [
  "docs/deploy/grafana-audit-legal-hold-release-notify.md",
  "docs/deploy/grafana-audit-legal-hold-release-notify.example.json",
  "scripts/notify-grafana-audit-legal-hold-release.mjs",
]) {
  if (!existsSync(p)) {
    console.error(`[verify-grafana-audit-legal-hold-release] missing ${p}`);
    process.exit(1);
  }
}

const bridge = readFileSync(
  "crates/lertiva-bridge/src/grafana_audit_legal_hold_release_notify.rs",
  "utf8"
);
if (!bridge.includes("grafana_audit_legal_hold_release_notify_enabled")) {
  console.error("[verify-grafana-audit-legal-hold-release] bridge module incomplete");
  process.exit(1);
}

console.log("[verify-grafana-audit-legal-hold-release] OK");

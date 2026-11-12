#!/usr/bin/env node
import { existsSync, readFileSync } from "node:fs";

for (const p of [
  "docs/deploy/grafana-audit-presign-expiry-notify.md",
  "docs/deploy/grafana-audit-presign-expiry-notify.example.json",
  "scripts/notify-grafana-audit-presign-expiry.mjs",
]) {
  if (!existsSync(p)) {
    console.error(`[verify-grafana-audit-presign-expiry] missing ${p}`);
    process.exit(1);
  }
}

const bridge = readFileSync(
  "crates/lertiva-bridge/src/grafana_audit_presign_expiry_notify.rs",
  "utf8"
);
if (!bridge.includes("grafana_audit_presign_expiry_notify_enabled")) {
  console.error("[verify-grafana-audit-presign-expiry] bridge module incomplete");
  process.exit(1);
}

console.log("[verify-grafana-audit-presign-expiry] OK");

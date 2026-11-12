#!/usr/bin/env node
import { existsSync, readFileSync } from "node:fs";

for (const p of [
  "docs/deploy/grafana-audit-multipart-upload.md",
  "docs/deploy/grafana-audit-multipart-upload.example.json",
  "scripts/upload-grafana-audit-multipart.mjs",
]) {
  if (!existsSync(p)) {
    console.error(`[verify-grafana-audit-multipart] missing ${p}`);
    process.exit(1);
  }
}

const bridge = readFileSync("crates/lertiva-bridge/src/grafana_audit_multipart.rs", "utf8");
if (!bridge.includes("grafana_audit_multipart_upload_enabled")) {
  console.error("[verify-grafana-audit-multipart] bridge module incomplete");
  process.exit(1);
}

console.log("[verify-grafana-audit-multipart] OK");

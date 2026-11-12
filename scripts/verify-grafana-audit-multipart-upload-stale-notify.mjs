#!/usr/bin/env node
import { existsSync } from "node:fs";

if (!existsSync("crates/lertiva-bridge/src/grafana_audit_multipart_upload_stale_notify.rs")) {
  console.error("[verify-grafana-audit-multipart-upload-stale] bridge missing");
  process.exit(1);
}

if (!existsSync("scripts/notify-grafana-audit-multipart-upload-stale.mjs")) {
  console.error("[verify-grafana-audit-multipart-upload-stale] notify script missing");
  process.exit(1);
}

if (!existsSync("docs/deploy/grafana-audit-multipart-upload-stale-notify.example.json")) {
  console.error("[verify-grafana-audit-multipart-upload-stale] example missing");
  process.exit(1);
}

console.log("[verify-grafana-audit-multipart-upload-stale] OK");

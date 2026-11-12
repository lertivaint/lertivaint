#!/usr/bin/env node
import { existsSync, readFileSync } from "node:fs";

const examplePath = "docs/deploy/grafana-audit-multipart-upload-stale-notify.example.json";
const dryRun =
  process.argv.includes("--dry-run") ||
  !process.env.LERTIVAINT_GRAFANA_AUDIT_MULTIPART_UPLOAD_STALE_NOTIFY;

if (!existsSync(examplePath)) {
  console.error("[grafana-audit-multipart-upload-stale] missing example");
  process.exit(1);
}

const event = JSON.parse(readFileSync(examplePath, "utf8"));
if (!event.object_key || event.stale_hours == null) {
  console.error("[grafana-audit-multipart-upload-stale] example needs object_key + stale_hours");
  process.exit(1);
}

const webhookUrl = process.env.GRAFANA_AUDIT_MULTIPART_UPLOAD_STALE_WEBHOOK_URL;
if (dryRun || !webhookUrl) {
  console.error(
    `[grafana-audit-multipart-upload-stale] dry-run OK — key=${event.object_key} stale=${event.stale_hours}h${webhookUrl ? "" : " (set GRAFANA_AUDIT_MULTIPART_UPLOAD_STALE_WEBHOOK_URL)"}`
  );
  process.exit(0);
}

console.error(
  `[grafana-audit-multipart-upload-stale] spike: multipart upload stale for ${event.object_key}`
);

#!/usr/bin/env node
import { existsSync, readFileSync } from "node:fs";

const examplePath = "docs/deploy/grafana-audit-presign-get-stale-notify.example.json";
const dryRun =
  process.argv.includes("--dry-run") || !process.env.LERTIVAINT_GRAFANA_AUDIT_PRESIGN_GET_STALE_NOTIFY;

if (!existsSync(examplePath)) {
  console.error("[grafana-audit-presign-get-stale] missing example");
  process.exit(1);
}

const event = JSON.parse(readFileSync(examplePath, "utf8"));
if (!event.object_key || event.stale_minutes == null) {
  console.error("[grafana-audit-presign-get-stale] example needs object_key + stale_minutes");
  process.exit(1);
}

const webhookUrl = process.env.GRAFANA_AUDIT_PRESIGN_GET_STALE_WEBHOOK_URL;
if (dryRun || !webhookUrl) {
  console.error(
    `[grafana-audit-presign-get-stale] dry-run OK — key=${event.object_key} stale=${event.stale_minutes}m${webhookUrl ? "" : " (set GRAFANA_AUDIT_PRESIGN_GET_STALE_WEBHOOK_URL)"}`
  );
  process.exit(0);
}

console.error(
  `[grafana-audit-presign-get-stale] spike: presign GET stale notify for ${event.object_key}`
);

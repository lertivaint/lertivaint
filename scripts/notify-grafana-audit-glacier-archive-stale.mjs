#!/usr/bin/env node
import { existsSync, readFileSync } from "node:fs";

const examplePath = "docs/deploy/grafana-audit-glacier-archive-stale-notify.example.json";
const dryRun =
  process.argv.includes("--dry-run") ||
  !process.env.LERTIVAINT_GRAFANA_AUDIT_GLACIER_ARCHIVE_STALE_NOTIFY;

if (!existsSync(examplePath)) {
  console.error("[grafana-audit-glacier-archive-stale] missing example");
  process.exit(1);
}

const event = JSON.parse(readFileSync(examplePath, "utf8"));
if (!event.object_key || event.stale_days == null) {
  console.error("[grafana-audit-glacier-archive-stale] example needs object_key + stale_days");
  process.exit(1);
}

const webhookUrl = process.env.GRAFANA_AUDIT_GLACIER_ARCHIVE_STALE_WEBHOOK_URL;
if (dryRun || !webhookUrl) {
  console.error(
    `[grafana-audit-glacier-archive-stale] dry-run OK — key=${event.object_key} stale=${event.stale_days}d${webhookUrl ? "" : " (set GRAFANA_AUDIT_GLACIER_ARCHIVE_STALE_WEBHOOK_URL)"}`
  );
  process.exit(0);
}

console.error(
  `[grafana-audit-glacier-archive-stale] spike: glacier archive stale notify for ${event.object_key}`
);

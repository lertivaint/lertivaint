#!/usr/bin/env node
import { existsSync, readFileSync } from "node:fs";

const examplePath = "docs/deploy/grafana-audit-glacier-archive-notify.example.json";
const dryRun =
  process.argv.includes("--dry-run") ||
  !process.env.LERTIVAINT_GRAFANA_AUDIT_GLACIER_ARCHIVE_NOTIFY;

if (!existsSync(examplePath)) {
  console.error("[grafana-audit-glacier-archive] missing example");
  process.exit(1);
}

const event = JSON.parse(readFileSync(examplePath, "utf8"));
if (!event.object_key || !event.storage_class) {
  console.error("[grafana-audit-glacier-archive] example needs object_key + storage_class");
  process.exit(1);
}

const webhookUrl = process.env.GRAFANA_AUDIT_GLACIER_ARCHIVE_WEBHOOK_URL;
if (dryRun || !webhookUrl) {
  console.error(
    `[grafana-audit-glacier-archive] dry-run OK — key=${event.object_key} class=${event.storage_class}${webhookUrl ? "" : " (set GRAFANA_AUDIT_GLACIER_ARCHIVE_WEBHOOK_URL)"}`
  );
  process.exit(0);
}

console.error(
  `[grafana-audit-glacier-archive] spike: glacier archive notify for ${event.object_key}`
);

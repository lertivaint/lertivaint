#!/usr/bin/env node
import { existsSync, readFileSync } from "node:fs";

const examplePath = "docs/deploy/grafana-audit-presign-expiry-notify.example.json";
const dryRun =
  process.argv.includes("--dry-run") ||
  !process.env.LERTIVAINT_GRAFANA_AUDIT_PRESIGN_EXPIRY_NOTIFY;

if (!existsSync(examplePath)) {
  console.error("[grafana-audit-presign-expiry] missing example");
  process.exit(1);
}

const event = JSON.parse(readFileSync(examplePath, "utf8"));
if (!event.object_key || !event.expires_in_sec) {
  console.error("[grafana-audit-presign-expiry] example needs object_key + expires_in_sec");
  process.exit(1);
}

const webhookUrl = process.env.GRAFANA_AUDIT_PRESIGN_WEBHOOK_URL;
if (dryRun || !webhookUrl) {
  console.error(
    `[grafana-audit-presign-expiry] dry-run OK — key=${event.object_key} ttl=${event.expires_in_sec}s${webhookUrl ? "" : " (set GRAFANA_AUDIT_PRESIGN_WEBHOOK_URL)"}`
  );
  process.exit(0);
}

console.error(
  `[grafana-audit-presign-expiry] spike: presign expiry notify for ${event.object_key}`
);

#!/usr/bin/env node
import { existsSync, readFileSync } from "node:fs";

const examplePath = "docs/deploy/grafana-audit-legal-hold-release-notify.example.json";
const dryRun =
  process.argv.includes("--dry-run") ||
  !process.env.LERTIVAINT_GRAFANA_AUDIT_LEGAL_HOLD_RELEASE_NOTIFY;

if (!existsSync(examplePath)) {
  console.error("[grafana-audit-legal-hold-release] missing example");
  process.exit(1);
}

const event = JSON.parse(readFileSync(examplePath, "utf8"));
if (!event.hold_id || !event.object_key) {
  console.error("[grafana-audit-legal-hold-release] example needs hold_id + object_key");
  process.exit(1);
}

const webhookUrl = process.env.GRAFANA_AUDIT_LEGAL_HOLD_WEBHOOK_URL;
if (dryRun || !webhookUrl) {
  console.error(
    `[grafana-audit-legal-hold-release] dry-run OK — hold=${event.hold_id} key=${event.object_key}${webhookUrl ? "" : " (set GRAFANA_AUDIT_LEGAL_HOLD_WEBHOOK_URL)"}`
  );
  process.exit(0);
}

console.error(
  `[grafana-audit-legal-hold-release] spike: legal hold release notify for ${event.object_key}`
);

#!/usr/bin/env node
import { existsSync, readFileSync } from "node:fs";

const examplePath = "docs/deploy/grafana-audit-legal-hold-pending-notify.example.json";
const dryRun =
  process.argv.includes("--dry-run") ||
  !process.env.LERTIVAINT_GRAFANA_AUDIT_LEGAL_HOLD_PENDING_NOTIFY;

if (!existsSync(examplePath)) {
  console.error("[grafana-audit-legal-hold-pending] missing example");
  process.exit(1);
}

const event = JSON.parse(readFileSync(examplePath, "utf8"));
if (!event.object_key || !event.hold_id) {
  console.error("[grafana-audit-legal-hold-pending] example needs object_key + hold_id");
  process.exit(1);
}

const webhookUrl = process.env.GRAFANA_AUDIT_LEGAL_HOLD_PENDING_WEBHOOK_URL;
if (dryRun || !webhookUrl) {
  console.error(
    `[grafana-audit-legal-hold-pending] dry-run OK — hold=${event.hold_id}${webhookUrl ? "" : " (set GRAFANA_AUDIT_LEGAL_HOLD_PENDING_WEBHOOK_URL)"}`
  );
  process.exit(0);
}

console.error(
  `[grafana-audit-legal-hold-pending] spike: legal hold pending notify for ${event.object_key}`
);

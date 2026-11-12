#!/usr/bin/env node
import { existsSync, readFileSync } from "node:fs";

const examplePath = "docs/deploy/grafana-audit-worm-lock-pending-notify.example.json";
const dryRun =
  process.argv.includes("--dry-run") ||
  !process.env.LERTIVAINT_GRAFANA_AUDIT_WORM_LOCK_PENDING_NOTIFY;

if (!existsSync(examplePath)) {
  console.error("[grafana-audit-worm-lock-pending] missing example");
  process.exit(1);
}

const event = JSON.parse(readFileSync(examplePath, "utf8"));
if (!event.object_key || event.pending_hours == null) {
  console.error("[grafana-audit-worm-lock-pending] example needs object_key + pending_hours");
  process.exit(1);
}

const webhookUrl = process.env.GRAFANA_AUDIT_WORM_LOCK_PENDING_WEBHOOK_URL;
if (dryRun || !webhookUrl) {
  console.error(
    `[grafana-audit-worm-lock-pending] dry-run OK — key=${event.object_key} pending=${event.pending_hours}h${webhookUrl ? "" : " (set GRAFANA_AUDIT_WORM_LOCK_PENDING_WEBHOOK_URL)"}`
  );
  process.exit(0);
}

console.error(
  `[grafana-audit-worm-lock-pending] spike: worm lock pending notify for ${event.object_key}`
);

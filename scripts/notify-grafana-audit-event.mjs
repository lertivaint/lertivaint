#!/usr/bin/env node
import { existsSync, readFileSync } from "node:fs";

const examplePath = "docs/deploy/grafana-audit-event-notify.example.json";
const dryRun =
  process.argv.includes("--dry-run") ||
  !process.env.LERTIVAINT_GRAFANA_AUDIT_EVENT_NOTIFY;

if (!existsSync(examplePath)) {
  console.error("[grafana-audit-event] missing example");
  process.exit(1);
}

const event = JSON.parse(readFileSync(examplePath, "utf8"));
if (!event.event_type || !event.object_key) {
  console.error("[grafana-audit-event] example needs event_type + object_key");
  process.exit(1);
}

const topicArn = process.env.GRAFANA_AUDIT_SNS_TOPIC_ARN ?? event.topic_arn;
if (dryRun || !topicArn) {
  console.error(
    `[grafana-audit-event] dry-run OK — would publish ${event.event_type} key=${event.object_key}${topicArn ? "" : " (set GRAFANA_AUDIT_SNS_TOPIC_ARN)"}`
  );
  process.exit(0);
}

console.error(`[grafana-audit-event] spike: notification ready for ${topicArn}`);

#!/usr/bin/env node
import { existsSync, readFileSync } from "node:fs";

const examplePath = "docs/deploy/grafana-audit-checksum-manifest-notify.example.json";
const dryRun =
  process.argv.includes("--dry-run") ||
  !process.env.LERTIVAINT_GRAFANA_AUDIT_CHECKSUM_MANIFEST_NOTIFY;

if (!existsSync(examplePath)) {
  console.error("[grafana-audit-checksum-manifest] missing example");
  process.exit(1);
}

const event = JSON.parse(readFileSync(examplePath, "utf8"));
if (!event.manifest_key || !event.algorithm) {
  console.error("[grafana-audit-checksum-manifest] example needs manifest_key + algorithm");
  process.exit(1);
}

const webhookUrl = process.env.GRAFANA_AUDIT_CHECKSUM_WEBHOOK_URL;
if (dryRun || !webhookUrl) {
  console.error(
    `[grafana-audit-checksum-manifest] dry-run OK — manifest=${event.manifest_key} alg=${event.algorithm}${webhookUrl ? "" : " (set GRAFANA_AUDIT_CHECKSUM_WEBHOOK_URL)"}`
  );
  process.exit(0);
}

console.error(
  `[grafana-audit-checksum-manifest] spike: checksum manifest notify for ${event.manifest_key}`
);

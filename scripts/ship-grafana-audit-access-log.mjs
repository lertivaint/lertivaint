#!/usr/bin/env node
import { existsSync, readFileSync } from "node:fs";

const examplePath = "docs/deploy/grafana-audit-access-log-ship.example.json";
const destKey =
  process.env.LERTIVAINT_GRAFANA_AUDIT_ACCESS_LOG_KEY ??
  "access-logs/compliance/latest.jsonl";
const dryRun =
  process.argv.includes("--dry-run") ||
  !process.env.LERTIVAINT_GRAFANA_AUDIT_ACCESS_LOG_SHIP;

if (!existsSync(examplePath)) {
  console.error("[grafana-audit-access-log] missing example");
  process.exit(1);
}

const spec = JSON.parse(readFileSync(examplePath, "utf8"));
if (!Array.isArray(spec.entries)) {
  console.error("[grafana-audit-access-log] example needs entries[]");
  process.exit(1);
}

const storeUrl = process.env.LERTIVAINT_OBJECT_STORE_URL;
const bytes = JSON.stringify(spec.entries).length;

if (dryRun || !storeUrl) {
  console.error(
    `[grafana-audit-access-log] dry-run OK — would ship key=${destKey} entries=${spec.entries.length} bytes=${bytes}${storeUrl ? "" : " (set LERTIVAINT_OBJECT_STORE_URL)"}`
  );
  process.exit(0);
}

if (process.env.LERTIVAINT_OBJECT_STORE_SIGV4 !== "1") {
  console.error("[grafana-audit-access-log] live ship requires LERTIVAINT_OBJECT_STORE_SIGV4=1");
  process.exit(1);
}

console.error(`[grafana-audit-access-log] spike: access log ready for ${storeUrl}/${destKey}`);

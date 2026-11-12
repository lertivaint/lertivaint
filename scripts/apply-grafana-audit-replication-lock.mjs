#!/usr/bin/env node
import { existsSync, readFileSync } from "node:fs";

const examplePath = "docs/deploy/grafana-audit-replication-lock.example.json";
const key =
  process.env.LERTIVAINT_GRAFANA_AUDIT_OBJECT_KEY ??
  "compliance/grafana-apply-audit.jsonl";
const dryRun =
  process.argv.includes("--dry-run") ||
  !process.env.LERTIVAINT_GRAFANA_AUDIT_REPLICATION_LOCK;

if (!existsSync(examplePath)) {
  console.error("[grafana-audit-replication] missing example");
  process.exit(1);
}

const policy = JSON.parse(readFileSync(examplePath, "utf8"));
const rule = policy.Rules?.[0];
if (!rule?.Destination?.Bucket) {
  console.error("[grafana-audit-replication] example needs replication destination bucket");
  process.exit(1);
}

const storeUrl = process.env.LERTIVAINT_OBJECT_STORE_URL;
const dest = rule.Destination.Bucket;
const status = rule.Status ?? "Enabled";

if (dryRun || !storeUrl) {
  console.error(
    `[grafana-audit-replication] dry-run OK — would enable replication status=${status} dest=${dest} key=${key}${storeUrl ? "" : " (set LERTIVAINT_OBJECT_STORE_URL)"}`
  );
  process.exit(0);
}

if (process.env.LERTIVAINT_OBJECT_STORE_SIGV4 !== "1") {
  console.error("[grafana-audit-replication] live lock requires LERTIVAINT_OBJECT_STORE_SIGV4=1");
  process.exit(1);
}

console.error(`[grafana-audit-replication] spike: replication lock ready for ${storeUrl}/${key}`);

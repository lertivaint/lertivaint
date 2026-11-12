#!/usr/bin/env node
import { existsSync, readFileSync } from "node:fs";

const examplePath = "docs/deploy/grafana-audit-restore-point.example.json";
const key =
  process.env.LERTIVAINT_GRAFANA_AUDIT_OBJECT_KEY ??
  "compliance/grafana-apply-audit.jsonl";
const dryRun =
  process.argv.includes("--dry-run") ||
  !process.env.LERTIVAINT_GRAFANA_AUDIT_RESTORE_POINT;

if (!existsSync(examplePath)) {
  console.error("[grafana-audit-restore] missing example");
  process.exit(1);
}

const restore = JSON.parse(readFileSync(examplePath, "utf8"));
if (!restore.restore_point_id || !restore.timestamp) {
  console.error("[grafana-audit-restore] example needs restore_point_id + timestamp");
  process.exit(1);
}

const storeUrl = process.env.LERTIVAINT_OBJECT_STORE_URL;
const pointId = restore.restore_point_id;

if (dryRun || !storeUrl) {
  console.error(
    `[grafana-audit-restore] dry-run OK — would register restore point=${pointId} for key=${key}${storeUrl ? "" : " (set LERTIVAINT_OBJECT_STORE_URL)"}`
  );
  process.exit(0);
}

if (process.env.LERTIVAINT_OBJECT_STORE_SIGV4 !== "1") {
  console.error("[grafana-audit-restore] live restore requires LERTIVAINT_OBJECT_STORE_SIGV4=1");
  process.exit(1);
}

console.error(`[grafana-audit-restore] spike: restore point ready for ${storeUrl}/${key}`);

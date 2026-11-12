#!/usr/bin/env node
import { existsSync, readFileSync } from "node:fs";
import { resolveGrafanaApplyAuditPath } from "./grafana-apply-audit-path.mjs";

const key =
  process.env.LERTIVAINT_GRAFANA_AUDIT_OBJECT_KEY ??
  "compliance/grafana-apply-audit.jsonl";
const dryRun =
  process.argv.includes("--dry-run") || !process.env.LERTIVAINT_GRAFANA_AUDIT_OBJECT_STORE;

const auditPath = resolveGrafanaApplyAuditPath({ dryRun });

if (!existsSync(auditPath)) {
  console.error("[grafana-audit-ship] missing audit file — run export first");
  process.exit(1);
}

const body = readFileSync(auditPath, "utf8").trim();
if (!body) {
  console.error("[grafana-audit-ship] empty audit log");
  process.exit(1);
}

for (const line of body.split("\n")) {
  JSON.parse(line);
}

const storeUrl = process.env.LERTIVAINT_OBJECT_STORE_URL;
if (dryRun || !storeUrl) {
  console.error(
    `[grafana-audit-ship] dry-run OK — would PUT key=${key} bytes=${body.length}${storeUrl ? "" : " (set LERTIVAINT_OBJECT_STORE_URL)"}`
  );
  process.exit(0);
}

console.error(`[grafana-audit-ship] spike: audit ready for ${storeUrl}/${key} (${body.length} bytes)`);

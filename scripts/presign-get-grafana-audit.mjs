#!/usr/bin/env node
import { existsSync, readFileSync } from "node:fs";
import { resolveGrafanaApplyAuditPath } from "./grafana-apply-audit-path.mjs";

const key =
  process.env.LERTIVAINT_GRAFANA_AUDIT_OBJECT_KEY ??
  "compliance/grafana-apply-audit.jsonl";
const dryRun =
  process.argv.includes("--dry-run") ||
  !process.env.LERTIVAINT_GRAFANA_AUDIT_PRESIGN_GET;

const expires =
  process.env.LERTIVAINT_OBJECT_STORE_PRESIGN_EXPIRES ?? "900";
const presign = process.env.LERTIVAINT_OBJECT_STORE_PRESIGN === "1";
const sigv4 = process.env.LERTIVAINT_OBJECT_STORE_SIGV4 === "1";
const storeUrl = process.env.LERTIVAINT_OBJECT_STORE_URL;

const auditPath = resolveGrafanaApplyAuditPath({ dryRun });
if (!existsSync(auditPath)) {
  console.error("[grafana-audit-presign-get] missing audit file — export first");
  process.exit(1);
}

const sample = readFileSync(auditPath, "utf8").trim().split("\n")[0];
JSON.parse(sample);

if (dryRun || !storeUrl) {
  console.error(
    `[grafana-audit-presign-get] dry-run OK — would presign GET key=${key} expires=${expires}s presign=${presign} sigv4=${sigv4}${storeUrl ? "" : " (set LERTIVAINT_OBJECT_STORE_URL)"}`
  );
  process.exit(0);
}

if (!presign && !sigv4) {
  console.error(
    "[grafana-audit-presign-get] live presign requires LERTIVAINT_OBJECT_STORE_PRESIGN=1 or SIGV4=1"
  );
  process.exit(1);
}

console.error(
  `[grafana-audit-presign-get] spike: presigned GET ready for ${storeUrl}/${key} (${expires}s)`
);

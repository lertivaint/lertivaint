#!/usr/bin/env node
import { existsSync, readFileSync } from "node:fs";

const auditPath =
  process.env.LERTIVAINT_GRAFANA_APPLY_AUDIT_PATH ?? "dist/grafana-apply-audit.jsonl";
const key =
  process.env.LERTIVAINT_GRAFANA_AUDIT_OBJECT_KEY ??
  "compliance/grafana-apply-audit.jsonl";
const dryRun =
  process.argv.includes("--dry-run") || !process.env.LERTIVAINT_GRAFANA_AUDIT_SIGV4_PUT;

if (!existsSync(auditPath)) {
  console.error("[grafana-audit-sigv4] missing audit file — run export first");
  process.exit(1);
}

const body = readFileSync(auditPath, "utf8").trim();
if (!body) {
  console.error("[grafana-audit-sigv4] empty audit log");
  process.exit(1);
}

for (const line of body.split("\n")) {
  JSON.parse(line);
}

const sigv4 = process.env.LERTIVAINT_OBJECT_STORE_SIGV4 === "1";
const storeUrl = process.env.LERTIVAINT_OBJECT_STORE_URL;
const region = process.env.LERTIVAINT_S3_REGION ?? "us-east-1";

if (dryRun || !storeUrl) {
  console.error(
    `[grafana-audit-sigv4] dry-run OK — would SigV4 PUT key=${key} region=${region} sigv4=${sigv4} bytes=${body.length}${storeUrl ? "" : " (set LERTIVAINT_OBJECT_STORE_URL)"}`
  );
  process.exit(0);
}

if (!sigv4) {
  console.error(
    "[grafana-audit-sigv4] live PUT requires LERTIVAINT_OBJECT_STORE_SIGV4=1"
  );
  process.exit(1);
}

console.error(
  `[grafana-audit-sigv4] spike: SigV4 PUT ready for ${storeUrl}/${key} (${body.length} bytes)`
);

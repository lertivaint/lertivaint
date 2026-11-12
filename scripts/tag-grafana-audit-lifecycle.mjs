#!/usr/bin/env node
import { existsSync, readFileSync } from "node:fs";
import { resolveGrafanaApplyAuditPath } from "./grafana-apply-audit-path.mjs";

const examplePath = "docs/deploy/grafana-audit-lifecycle-tags.example.json";
const key =
  process.env.LERTIVAINT_GRAFANA_AUDIT_OBJECT_KEY ??
  "compliance/grafana-apply-audit.jsonl";
const dryRun =
  process.argv.includes("--dry-run") ||
  !process.env.LERTIVAINT_GRAFANA_AUDIT_LIFECYCLE_TAG;

if (!existsSync(examplePath)) {
  console.error("[grafana-audit-lifecycle] missing tag example");
  process.exit(1);
}

const tags = JSON.parse(readFileSync(examplePath, "utf8"));
if (!tags.lifecycle || !tags.compliance_class) {
  console.error("[grafana-audit-lifecycle] example needs lifecycle + compliance_class");
  process.exit(1);
}

const auditPath = resolveGrafanaApplyAuditPath({ dryRun });
if (!existsSync(auditPath)) {
  console.error("[grafana-audit-lifecycle] missing audit file");
  process.exit(1);
}

const storeUrl = process.env.LERTIVAINT_OBJECT_STORE_URL;
const retentionDays =
  process.env.LERTIVAINT_GRAFANA_AUDIT_RETENTION_DAYS ?? tags.retention_days ?? "365";

if (dryRun || !storeUrl) {
  console.error(
    `[grafana-audit-lifecycle] dry-run OK — would tag key=${key} lifecycle=${tags.lifecycle} retention=${retentionDays}d${storeUrl ? "" : " (set LERTIVAINT_OBJECT_STORE_URL)"}`
  );
  process.exit(0);
}

if (process.env.LERTIVAINT_OBJECT_STORE_SIGV4 !== "1") {
  console.error(
    "[grafana-audit-lifecycle] live tag requires LERTIVAINT_OBJECT_STORE_SIGV4=1"
  );
  process.exit(1);
}

console.error(
  `[grafana-audit-lifecycle] spike: object tags ready for ${storeUrl}/${key}`
);

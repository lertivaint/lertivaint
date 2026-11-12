#!/usr/bin/env node
import { existsSync, readFileSync } from "node:fs";

const manifestPath = "docs/deploy/grafana-audit-version-manifest.example.json";
const key =
  process.env.LERTIVAINT_GRAFANA_AUDIT_OBJECT_KEY ??
  "compliance/grafana-apply-audit.jsonl";
const dryRun =
  process.argv.includes("--dry-run") ||
  !process.env.LERTIVAINT_GRAFANA_AUDIT_OBJECT_VERSION;

if (!existsSync(manifestPath)) {
  console.error("[grafana-audit-version] missing manifest example");
  process.exit(1);
}

const manifest = JSON.parse(readFileSync(manifestPath, "utf8"));
if (!manifest.versioning || manifest.versioning.status !== "Enabled") {
  console.error("[grafana-audit-version] manifest must enable versioning");
  process.exit(1);
}

let auditPath =
  process.env.LERTIVAINT_GRAFANA_APPLY_AUDIT_PATH ?? "dist/grafana-apply-audit.jsonl";
const exampleAuditPath = "docs/grafana/apply-audit.example.jsonl";
if (!existsSync(auditPath) && dryRun && existsSync(exampleAuditPath)) {
  auditPath = exampleAuditPath;
}
if (!existsSync(auditPath)) {
  console.error("[grafana-audit-version] missing audit file");
  process.exit(1);
}

const lineCount = readFileSync(auditPath, "utf8").trim().split("\n").length;
const storeUrl = process.env.LERTIVAINT_OBJECT_STORE_URL;
const nextVersion = process.env.LERTIVAINT_GRAFANA_AUDIT_VERSION_ID ?? "v1";

if (dryRun || !storeUrl) {
  console.error(
    `[grafana-audit-version] dry-run OK — would version key=${key} versionId=${nextVersion} lines=${lineCount}${storeUrl ? "" : " (set LERTIVAINT_OBJECT_STORE_URL)"}`
  );
  process.exit(0);
}

if (process.env.LERTIVAINT_OBJECT_STORE_SIGV4 !== "1") {
  console.error("[grafana-audit-version] live version requires LERTIVAINT_OBJECT_STORE_SIGV4=1");
  process.exit(1);
}

console.error(`[grafana-audit-version] spike: version manifest ready for ${storeUrl}/${key}`);

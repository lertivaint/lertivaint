#!/usr/bin/env node
import { existsSync, readFileSync } from "node:fs";

const examplePath = "docs/deploy/grafana-audit-multipart-upload.example.json";
const key =
  process.env.LERTIVAINT_GRAFANA_AUDIT_OBJECT_KEY ??
  "compliance/grafana-apply-audit.jsonl";
const dryRun =
  process.argv.includes("--dry-run") ||
  !process.env.LERTIVAINT_GRAFANA_AUDIT_MULTIPART_UPLOAD;

if (!existsSync(examplePath)) {
  console.error("[grafana-audit-multipart] missing example");
  process.exit(1);
}

const spec = JSON.parse(readFileSync(examplePath, "utf8"));
if (!spec.part_size_bytes || !Number.isFinite(spec.part_count)) {
  console.error("[grafana-audit-multipart] example needs part_size_bytes + part_count");
  process.exit(1);
}

const storeUrl = process.env.LERTIVAINT_OBJECT_STORE_URL;
const parts = spec.part_count;

if (dryRun || !storeUrl) {
  console.error(
    `[grafana-audit-multipart] dry-run OK — would UploadPart key=${key} parts=${parts} partSize=${spec.part_size_bytes}${storeUrl ? "" : " (set LERTIVAINT_OBJECT_STORE_URL)"}`
  );
  process.exit(0);
}

if (process.env.LERTIVAINT_OBJECT_STORE_SIGV4 !== "1") {
  console.error("[grafana-audit-multipart] live upload requires LERTIVAINT_OBJECT_STORE_SIGV4=1");
  process.exit(1);
}

console.error(`[grafana-audit-multipart] spike: multipart ready for ${storeUrl}/${key}`);

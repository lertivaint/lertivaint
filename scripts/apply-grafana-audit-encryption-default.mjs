#!/usr/bin/env node
import { existsSync, readFileSync } from "node:fs";

const examplePath = "docs/deploy/grafana-audit-encryption-default.example.json";
const key =
  process.env.LERTIVAINT_GRAFANA_AUDIT_OBJECT_KEY ??
  "compliance/grafana-apply-audit.jsonl";
const dryRun =
  process.argv.includes("--dry-run") ||
  !process.env.LERTIVAINT_GRAFANA_AUDIT_ENCRYPTION_DEFAULT;

if (!existsSync(examplePath)) {
  console.error("[grafana-audit-encryption] missing example");
  process.exit(1);
}

const encryption = JSON.parse(readFileSync(examplePath, "utf8"));
if (!encryption.ServerSideEncryption) {
  console.error("[grafana-audit-encryption] example needs ServerSideEncryption");
  process.exit(1);
}

const storeUrl = process.env.LERTIVAINT_OBJECT_STORE_URL;
const sse = encryption.ServerSideEncryption;
const kmsKeyId = encryption.SSEKMSKeyId ?? "alias/lertivaint-audit";

if (dryRun || !storeUrl) {
  console.error(
    `[grafana-audit-encryption] dry-run OK — would default SSE=${sse} kms=${kmsKeyId} key=${key}${storeUrl ? "" : " (set LERTIVAINT_OBJECT_STORE_URL)"}`
  );
  process.exit(0);
}

if (process.env.LERTIVAINT_OBJECT_STORE_SIGV4 !== "1") {
  console.error("[grafana-audit-encryption] live default encryption requires LERTIVAINT_OBJECT_STORE_SIGV4=1");
  process.exit(1);
}

console.error(`[grafana-audit-encryption] spike: default encryption ready for ${storeUrl}/${key}`);

#!/usr/bin/env node
import { createHash } from "node:crypto";
import { existsSync, readFileSync } from "node:fs";

const examplePath = "docs/deploy/grafana-audit-checksum-manifest.example.json";
const auditPath =
  process.env.LERTIVAINT_GRAFANA_APPLY_AUDIT_PATH ?? "dist/grafana-apply-audit.jsonl";
const dryRun =
  process.argv.includes("--dry-run") ||
  !process.env.LERTIVAINT_GRAFANA_AUDIT_CHECKSUM_MANIFEST;

if (!existsSync(examplePath)) {
  console.error("[grafana-audit-checksum] missing example");
  process.exit(1);
}

const spec = JSON.parse(readFileSync(examplePath, "utf8"));
if (!spec.algorithm || !spec.object_key) {
  console.error("[grafana-audit-checksum] example needs algorithm + object_key");
  process.exit(1);
}

let checksum = spec.placeholder_checksum ?? "0000000000000000000000000000000000000000000000000000000000000000";
if (existsSync(auditPath)) {
  const body = readFileSync(auditPath, "utf8");
  checksum = createHash(spec.algorithm).update(body).digest("hex");
}

const storeUrl = process.env.LERTIVAINT_OBJECT_STORE_URL;
if (dryRun || !storeUrl) {
  console.error(
    `[grafana-audit-checksum] dry-run OK — ${spec.algorithm}=${checksum.slice(0, 12)}… key=${spec.object_key}${storeUrl ? "" : " (set LERTIVAINT_OBJECT_STORE_URL)"}`
  );
  process.exit(0);
}

if (process.env.LERTIVAINT_OBJECT_STORE_SIGV4 !== "1") {
  console.error("[grafana-audit-checksum] live manifest requires LERTIVAINT_OBJECT_STORE_SIGV4=1");
  process.exit(1);
}

console.error(`[grafana-audit-checksum] spike: checksum manifest ready for ${storeUrl}`);

#!/usr/bin/env node
import { existsSync, readFileSync } from "node:fs";

const examplePath = "docs/deploy/grafana-audit-bucket-policy-lock.example.json";
const prefix =
  process.env.LERTIVAINT_GRAFANA_AUDIT_OBJECT_PREFIX ??
  "compliance/grafana-apply-audit";
const dryRun =
  process.argv.includes("--dry-run") ||
  !process.env.LERTIVAINT_GRAFANA_AUDIT_BUCKET_POLICY_LOCK;

if (!existsSync(examplePath)) {
  console.error("[grafana-audit-bucket-policy] missing example");
  process.exit(1);
}

const policy = JSON.parse(readFileSync(examplePath, "utf8"));
const stmt = policy.Statement?.[0];
if (!stmt?.Effect || !stmt?.Action?.length) {
  console.error("[grafana-audit-bucket-policy] example needs Statement Effect+Action");
  process.exit(1);
}

const storeUrl = process.env.LERTIVAINT_OBJECT_STORE_URL;
const effect = stmt.Effect;

if (dryRun || !storeUrl) {
  console.error(
    `[grafana-audit-bucket-policy] dry-run OK — would PUT bucket policy effect=${effect} prefix=${prefix}${storeUrl ? "" : " (set LERTIVAINT_OBJECT_STORE_URL)"}`
  );
  process.exit(0);
}

if (process.env.LERTIVAINT_OBJECT_STORE_SIGV4 !== "1") {
  console.error("[grafana-audit-bucket-policy] live policy requires LERTIVAINT_OBJECT_STORE_SIGV4=1");
  process.exit(1);
}

console.error(`[grafana-audit-bucket-policy] spike: bucket policy lock ready for ${storeUrl}`);

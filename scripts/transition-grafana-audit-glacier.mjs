#!/usr/bin/env node
import { existsSync, readFileSync } from "node:fs";

const policyPath = "docs/deploy/grafana-audit-glacier-policy.example.json";
const key =
  process.env.LERTIVAINT_GRAFANA_AUDIT_OBJECT_KEY ??
  "compliance/grafana-apply-audit.jsonl";
const dryRun =
  process.argv.includes("--dry-run") ||
  !process.env.LERTIVAINT_GRAFANA_AUDIT_GLACIER_TRANSITION;

if (!existsSync(policyPath)) {
  console.error("[grafana-audit-glacier] missing policy example");
  process.exit(1);
}

const policy = JSON.parse(readFileSync(policyPath, "utf8"));
const rule = policy.Rules?.[0];
if (!rule?.Transitions?.length) {
  console.error("[grafana-audit-glacier] policy needs lifecycle transition rule");
  process.exit(1);
}

const target = rule.Transitions[0].StorageClass ?? "GLACIER";
const days = rule.Transitions[0].Days ?? 90;
const storeUrl = process.env.LERTIVAINT_OBJECT_STORE_URL;

if (dryRun || !storeUrl) {
  console.error(
    `[grafana-audit-glacier] dry-run OK — would transition key=${key} to ${target} after ${days}d${storeUrl ? "" : " (set LERTIVAINT_OBJECT_STORE_URL)"}`
  );
  process.exit(0);
}

if (process.env.LERTIVAINT_OBJECT_STORE_SIGV4 !== "1") {
  console.error("[grafana-audit-glacier] live transition requires LERTIVAINT_OBJECT_STORE_SIGV4=1");
  process.exit(1);
}

console.error(`[grafana-audit-glacier] spike: lifecycle transition ready for ${storeUrl}/${key}`);

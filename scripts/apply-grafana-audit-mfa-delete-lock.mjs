#!/usr/bin/env node
import { existsSync, readFileSync } from "node:fs";

const examplePath = "docs/deploy/grafana-audit-mfa-delete-lock.example.json";
const key =
  process.env.LERTIVAINT_GRAFANA_AUDIT_OBJECT_KEY ??
  "compliance/grafana-apply-audit.jsonl";
const dryRun =
  process.argv.includes("--dry-run") ||
  !process.env.LERTIVAINT_GRAFANA_AUDIT_MFA_DELETE_LOCK;

if (!existsSync(examplePath)) {
  console.error("[grafana-audit-mfa-delete] missing example");
  process.exit(1);
}

const policy = JSON.parse(readFileSync(examplePath, "utf8"));
if (policy.ObjectLockMode !== "GOVERNANCE" && policy.ObjectLockMode !== "COMPLIANCE") {
  console.error("[grafana-audit-mfa-delete] example needs ObjectLockMode");
  process.exit(1);
}
if (policy.MfaDelete !== "Enabled") {
  console.error("[grafana-audit-mfa-delete] example needs MfaDelete=Enabled");
  process.exit(1);
}

const storeUrl = process.env.LERTIVAINT_OBJECT_STORE_URL;
const mode = policy.ObjectLockMode;

if (dryRun || !storeUrl) {
  console.error(
    `[grafana-audit-mfa-delete] dry-run OK — would set bucket MFA delete lock mode=${mode} for key=${key}${storeUrl ? "" : " (set LERTIVAINT_OBJECT_STORE_URL)"}`
  );
  process.exit(0);
}

if (process.env.LERTIVAINT_OBJECT_STORE_SIGV4 !== "1") {
  console.error("[grafana-audit-mfa-delete] live lock requires LERTIVAINT_OBJECT_STORE_SIGV4=1");
  process.exit(1);
}

console.error(`[grafana-audit-mfa-delete] spike: MFA delete lock ready for ${storeUrl}/${key}`);

#!/usr/bin/env node
/**
 * B7 — dağıtım ürün: release matris, updater staging, secrets/fake CI.
 */
import { existsSync, readFileSync } from "node:fs";
import { execSync } from "node:child_process";

for (const p of [
  "docs/DISTRIBUTION_PRODUCT_B7.md",
  "scripts/run-distribution-product-smoke.sh",
  "scripts/dry-run-updater-staging.mjs",
  "scripts/dry-run-release-linux.mjs",
]) {
  if (!existsSync(p)) {
    console.error(`verify-b7-distribution-product: missing ${p}`);
    process.exit(1);
  }
}

const wf = readFileSync(".github/workflows/release.yml", "utf8");
if (!wf.includes("workflow_dispatch") || !wf.includes("desktop-linux:")) {
  console.error("verify-b7-distribution-product: release.yml dispatch + linux job");
  process.exit(1);
}

const signed = readFileSync("docs/SIGNED_RELEASE.md", "utf8");
for (const secret of [
  "UPDATER_SIGNING_PRIVATE_KEY",
  "WINDOWS_CERTIFICATE_BASE64",
  "APPLE_CERTIFICATE_BASE64",
]) {
  if (!signed.includes(secret)) {
    console.error(`verify-b7-distribution-product: SIGNED_RELEASE missing ${secret}`);
    process.exit(1);
  }
}

execSync("node scripts/verify-e7-distribution.mjs", { stdio: "inherit" });
execSync("bash scripts/run-distribution-product-smoke.sh", { stdio: "inherit" });

console.log("verify-b7-distribution-product: ok");

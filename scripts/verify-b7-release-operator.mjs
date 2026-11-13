#!/usr/bin/env node
/**
 * A0.PD4 — operasyonel tag release checklist (secret’lar forge’da; kod doğrulaması).
 */
import { existsSync, readFileSync } from "node:fs";

for (const p of [
  "docs/PRODUCT_DEVELOPMENT_MERGE_A0.md",
  "docs/PRODUCT_DEVELOPMENT_UD7_MERGE.md",
  "docs/SIGNED_RELEASE.md",
  "docs/B7_FORGE_OPERATOR.md",
  "docs/UPDATER.md",
  ".github/workflows/release.yml",
]) {
  if (!existsSync(p)) {
    console.error(`verify-b7-release-operator: missing ${p}`);
    process.exit(1);
  }
}

const merge = readFileSync("docs/PRODUCT_DEVELOPMENT_MERGE_A0.md", "utf8");
if (!merge.includes("A0.PD4") || !merge.includes("release.yml")) {
  console.error("verify-b7-release-operator: merge doc PD4");
  process.exit(1);
}

const signed = readFileSync("docs/SIGNED_RELEASE.md", "utf8");
for (const secret of [
  "WINDOWS_CERTIFICATE_BASE64",
  "APPLE_API_KEY_ID",
  "UPDATER_SIGNING_PRIVATE_KEY",
]) {
  if (!signed.includes(secret)) {
    console.error(`verify-b7-release-operator: SIGNED_RELEASE missing ${secret}`);
    process.exit(1);
  }
}

const ud7 = readFileSync("docs/PRODUCT_DEVELOPMENT_UD7_MERGE.md", "utf8");
if (!ud7.includes("A1.PD3") || !ud7.includes("verify-b7-release-operator")) {
  console.error("verify-b7-release-operator: UD7 merge A1.PD3");
  process.exit(1);
}

console.log("verify-b7-release-operator: ok (forge secrets + tag dispatch documented)");

#!/usr/bin/env node
/**
 * A0 — ürün dalı merge öncesi: UD verify + B7 + CI branch contract.
 */
import { existsSync, readFileSync } from "node:fs";
import { execSync } from "node:child_process";

const productBase = "cursor/product-development-wave-1-7ba5";
const integrationBase = "cursor/program-e1-e13-integration-7ba5";

for (const wf of ["check.yml", "rust.yml", "web-compat.yml", "rust-matrix.yml"]) {
  const path = `.github/workflows/${wf}`;
  const text = readFileSync(path, "utf8");
  if (!text.includes(productBase)) {
    console.error(`verify-product-development-merge-a0: ${wf} missing ${productBase}`);
    process.exit(1);
  }
  if (!text.includes(integrationBase)) {
    console.error(`verify-product-development-merge-a0: ${wf} missing ${integrationBase}`);
    process.exit(1);
  }
}

for (const doc of [
  "docs/PRODUCT_DEVELOPMENT_MERGE_A0.md",
  "docs/PRODUCT_DEVELOPMENT_UD7_MERGE.md",
  "docs/PRODUCT_DEVELOPMENT_WAVE.md",
  "docs/MERGE_DEPLOY_GATE.md",
]) {
  if (!existsSync(doc)) {
    console.error(`verify-product-development-merge-a0: missing ${doc}`);
    process.exit(1);
  }
}

const mergeDoc = readFileSync("docs/MERGE_DEPLOY_GATE.md", "utf8");
if (!mergeDoc.includes("#543") || !mergeDoc.includes(productBase)) {
  console.error("verify-product-development-merge-a0: MERGE_DEPLOY_GATE must cite #543");
  process.exit(1);
}
const ud7Base = "cursor/product-deepening-wave10-7ba5";
if (!mergeDoc.includes("#544") || !mergeDoc.includes(ud7Base)) {
  console.error("verify-product-development-merge-a0: MERGE_DEPLOY_GATE must cite #544 UD7");
  process.exit(1);
}

execSync("node scripts/verify-product-development-100.mjs", { stdio: "inherit" });
execSync("node scripts/verify-b7-distribution-product.mjs", { stdio: "inherit" });
if (existsSync("scripts/verify-b7-release-operator.mjs")) {
  execSync("node scripts/verify-b7-release-operator.mjs", { stdio: "inherit" });
}

console.log("verify-product-development-merge-a0: ok (A0.PD1–PD4)");

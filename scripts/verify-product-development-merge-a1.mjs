#!/usr/bin/env node
/**
 * A1 — UD7 merge + verify-100 wave-10 kapısı.
 */
import { existsSync, readFileSync } from "node:fs";
import { execSync } from "node:child_process";

const ud7Doc = "docs/PRODUCT_DEVELOPMENT_UD7_MERGE.md";
if (!existsSync(ud7Doc)) {
  console.error("verify-product-development-merge-a1: missing UD7 merge doc");
  process.exit(1);
}

const gate = readFileSync("docs/MERGE_DEPLOY_GATE.md", "utf8");
if (!gate.includes("#544") || !gate.includes("product-deepening-wave10")) {
  console.error("verify-product-development-merge-a1: MERGE_DEPLOY_GATE #544");
  process.exit(1);
}

const hundred = readFileSync("scripts/verify-product-development-100.mjs", "utf8");
if (!hundred.includes("verify-product-development-wave-10.mjs")) {
  console.error("verify-product-development-merge-a1: verify-100 wave-10");
  process.exit(1);
}

const checkYml = readFileSync(".github/workflows/check.yml", "utf8");
if (!checkYml.includes("verify-product-development-merge-a1.mjs")) {
  console.error("verify-product-development-merge-a1: check.yml A1 gate step");
  process.exit(1);
}

execSync("node scripts/verify-product-development-wave-10.mjs", { stdio: "inherit" });
execSync("node scripts/verify-product-development-merge-a0.mjs", { stdio: "inherit" });

console.log("verify-product-development-merge-a1: ok (A1.PD1–PD2)");

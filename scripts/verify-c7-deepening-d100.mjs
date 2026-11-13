#!/usr/bin/env node
/**
 * C7 ölçek D %100 — dağıtım derinlik (secret yok).
 */
import { existsSync, readFileSync } from "node:fs";
import { execSync } from "node:child_process";

for (const p of [
  "docs/DISTRIBUTION_COMPETITOR_D100.md",
  "crates/lertiva-core/src/distribution_depth.rs",
  "docs/DISTRIBUTION_PRODUCT_B7.md",
]) {
  if (!existsSync(p)) {
    console.error(`verify-c7-deepening-d100: missing ${p}`);
    process.exit(1);
  }
}

const depth = readFileSync("crates/lertiva-core/src/distribution_depth.rs", "utf8");
for (const needle of [
  "D100_DISTRIBUTION_SURFACES",
  "c7_distribution_depth_competitor_gate",
  "distribution_depth_host_status",
]) {
  if (!depth.includes(needle)) {
    console.error(`verify-c7-deepening-d100: depth missing ${needle}`);
    process.exit(1);
  }
}

const mainJs = readFileSync("apps/explorer-desktop/ui/main.js", "utf8");
if (!mainJs.includes("distribution_depth_host_status")) {
  console.error("verify-c7-deepening-d100: UI must call distribution_depth_host_status");
  process.exit(1);
}

execSync("node scripts/verify-c7-distribution-competitor.mjs", { stdio: "inherit" });
execSync("cargo test -p lertiva-core c7_distribution --quiet", { stdio: "inherit" });

console.log("verify-c7-deepening-d100: ok (ölçek D dağıtım %100)");

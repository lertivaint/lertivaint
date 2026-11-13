#!/usr/bin/env node
/**
 * C5 ölçek D %100 — OSR → GPU derinlik (secret yok).
 */
import { existsSync, readFileSync } from "node:fs";
import { execSync } from "node:child_process";

for (const p of [
  "docs/OSR_COMPETITOR_D100.md",
  "crates/lertiva-core/src/osr_depth.rs",
  "docs/OSR_HARDWARE_MATRIX.md",
  "docs/OSR_PRODUCTION.md",
  "scripts/run-osr-e2e-wired-smoke.sh",
]) {
  if (!existsSync(p)) {
    console.error(`verify-c5-deepening-d100: missing ${p}`);
    process.exit(1);
  }
}

const depth = readFileSync("crates/lertiva-core/src/osr_depth.rs", "utf8");
for (const needle of [
  "D100_OSR_SURFACES",
  "c5_osr_depth_competitor_gate",
  "osr_depth_host_status",
]) {
  if (!depth.includes(needle)) {
    console.error(`verify-c5-deepening-d100: depth missing ${needle}`);
    process.exit(1);
  }
}

const mainJs = readFileSync("apps/explorer-desktop/ui/main.js", "utf8");
if (!mainJs.includes("osr_depth_host_status")) {
  console.error("verify-c5-deepening-d100: UI must call osr_depth_host_status");
  process.exit(1);
}

execSync("node scripts/verify-c5-osr-competitor.mjs", { stdio: "inherit" });
execSync("cargo test -p lertiva-core c5_osr --quiet", { stdio: "inherit" });

console.log("verify-c5-deepening-d100: ok (ölçek D OSR %100)");

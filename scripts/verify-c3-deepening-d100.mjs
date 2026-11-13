#!/usr/bin/env node
/**
 * C3 ölçek D %100 — CEF motor derinlik (secret yok).
 */
import { existsSync, readFileSync } from "node:fs";
import { execSync } from "node:child_process";

for (const p of [
  "docs/CEF_COMPETITOR_D100.md",
  "crates/lertiva-bridge/src/cef_engine_depth.rs",
  "docs/CEF_BINARY_MATRIX.md",
  "testdata/cef/production-smoke-urls.json",
]) {
  if (!existsSync(p)) {
    console.error(`verify-c3-deepening-d100: missing ${p}`);
    process.exit(1);
  }
}

const depth = readFileSync("crates/lertiva-bridge/src/cef_engine_depth.rs", "utf8");
for (const needle of [
  "D100_CEF_SURFACES",
  "c3_cef_depth_competitor_gate",
  "cef_engine_depth_host_status",
]) {
  if (!depth.includes(needle)) {
    console.error(`verify-c3-deepening-d100: depth missing ${needle}`);
    process.exit(1);
  }
}

const mainJs = readFileSync("apps/explorer-desktop/ui/main.js", "utf8");
if (!mainJs.includes("cef_engine_depth_host_status")) {
  console.error("verify-c3-deepening-d100: UI must call cef_engine_depth_host_status");
  process.exit(1);
}

execSync("node scripts/verify-c3-cef-competitor.mjs", { stdio: "inherit" });
execSync("cargo test -p lertiva-bridge c3_cef --quiet", { stdio: "inherit" });

console.log("verify-c3-deepening-d100: ok (ölçek D CEF %100)");

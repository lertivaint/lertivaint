#!/usr/bin/env node
/**
 * C12 ölçek D %100 — mobil derinlik (secret yok).
 */
import { existsSync, readFileSync } from "node:fs";
import { execSync } from "node:child_process";

for (const p of [
  "docs/MOBILE_COMPETITOR_D100.md",
  "crates/lertiva-mobile/src/mobile_depth.rs",
]) {
  if (!existsSync(p)) {
    console.error(`verify-c12-deepening-d100: missing ${p}`);
    process.exit(1);
  }
}

const lib = readFileSync("crates/lertiva-mobile/src/lib.rs", "utf8");
for (const needle of [
  "D100_MOBILE_SURFACES",
  "touch_gesture_stub",
  "deep_link_stub",
  "mobile_depth_host_status",
]) {
  if (!lib.includes(needle)) {
    console.error(`verify-c12-deepening-d100: lib missing ${needle}`);
    process.exit(1);
  }
}

const mainJs = readFileSync("apps/explorer-desktop/ui/main.js", "utf8");
if (!mainJs.includes("mobile_depth_host_status")) {
  console.error("verify-c12-deepening-d100: UI must call mobile_depth_host_status");
  process.exit(1);
}

execSync("node scripts/verify-c12-mobile-competitor.mjs", { stdio: "inherit" });
execSync("cargo test -p lertiva-mobile c12_ --quiet", { stdio: "inherit" });

console.log("verify-c12-deepening-d100: ok (ölçek D mobil %100)");

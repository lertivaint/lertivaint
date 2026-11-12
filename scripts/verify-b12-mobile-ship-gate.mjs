#!/usr/bin/env node
/**
 * B12 — Mobile ship: Android gate, iOS pipeline, parity 80%+.
 */
import { existsSync, readFileSync } from "node:fs";
import { execSync } from "node:child_process";

for (const p of [
  "docs/MOBILE_PRODUCT_B12.md",
  "docs/mobile/DESKTOP_PARITY.md",
  "docs/mobile/IOS_BUILD_PIPELINE.md",
  "apps/explorer-mobile/android-debug-apk-gate.json",
  "scripts/build-android-debug-apk.sh",
  "scripts/gate-android-debug-apk.mjs",
  "scripts/gate-ios-build.mjs",
]) {
  if (!existsSync(p)) {
    console.error(`verify-b12-mobile-ship-gate: missing ${p}`);
    process.exit(1);
  }
}

const parity = readFileSync("docs/mobile/DESKTOP_PARITY.md", "utf8");
if (!parity.includes("| Durum |") || !parity.includes("done")) {
  console.error("verify-b12-mobile-ship-gate: DESKTOP_PARITY missing status column");
  process.exit(1);
}

const wf = readFileSync(".github/workflows/mobile-ship-gate.yml", "utf8");
if (!wf.includes("android-static-gate") || !wf.includes("ios-pipeline-gate")) {
  console.error("verify-b12-mobile-ship-gate: mobile-ship-gate.yml incomplete");
  process.exit(1);
}

const rust = readFileSync("crates/lertiva-mobile/src/lib.rs", "utf8");
for (const needle of ["parity_meets_ship_gate", "android_apk_gate_ready", "ParityStatus"]) {
  if (!rust.includes(needle)) {
    console.error(`verify-b12-mobile-ship-gate: lertiva-mobile missing ${needle}`);
    process.exit(1);
  }
}

execSync("bash scripts/run-mobile-product-smoke.sh", { stdio: "inherit" });
execSync("node scripts/verify-e12-mobile.mjs", { stdio: "inherit" });

console.log("verify-b12-mobile-ship-gate: ok");

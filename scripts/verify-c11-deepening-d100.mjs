#!/usr/bin/env node
/**
 * C11 ölçek D %100 — DevTools/CDP derinlik (secret yok).
 */
import { existsSync, readFileSync } from "node:fs";
import { execSync } from "node:child_process";

for (const p of [
  "docs/DEVTOOLS_COMPETITOR_D100.md",
  "crates/lertiva-core/src/devtools_depth.rs",
]) {
  if (!existsSync(p)) {
    console.error(`verify-c11-deepening-d100: missing ${p}`);
    process.exit(1);
  }
}

const depth = readFileSync("crates/lertiva-core/src/devtools_depth.rs", "utf8");
for (const needle of [
  "c11_devtools_depth_competitor_gate",
  "cdp_list_targets_stub",
  "cdp_dispatch_stub",
  "devtools_depth_host_status",
]) {
  if (!depth.includes(needle)) {
    console.error(`verify-c11-deepening-d100: depth missing ${needle}`);
    process.exit(1);
  }
}

const mainJs = readFileSync("apps/explorer-desktop/ui/main.js", "utf8");
if (!mainJs.includes("devtools_depth_host_status")) {
  console.error("verify-c11-deepening-d100: UI must call devtools_depth_host_status");
  process.exit(1);
}

execSync("node scripts/verify-c11-devtools-competitor.mjs", { stdio: "inherit" });
execSync("cargo test -p lertiva-core c11_devtools --quiet", { stdio: "inherit" });

console.log("verify-c11-deepening-d100: ok (ölçek D devtools %100)");

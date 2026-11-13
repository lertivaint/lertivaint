#!/usr/bin/env node
/**
 * C4 ölçek D %100 — sandbox derinlik (secret yok).
 */
import { existsSync, readFileSync } from "node:fs";
import { execSync } from "node:child_process";

for (const p of [
  "docs/SANDBOX_COMPETITOR_D100.md",
  "crates/lertiva-core/src/sandbox_depth.rs",
  "docs/SANDBOX_CAPABILITIES.md",
]) {
  if (!existsSync(p)) {
    console.error(`verify-c4-deepening-d100: missing ${p}`);
    process.exit(1);
  }
}

const depth = readFileSync("crates/lertiva-core/src/sandbox_depth.rs", "utf8");
for (const needle of [
  "D100_SANDBOX_SURFACES",
  "c4_sandbox_depth_competitor_gate",
  "sandbox_depth_host_status",
]) {
  if (!depth.includes(needle)) {
    console.error(`verify-c4-deepening-d100: depth missing ${needle}`);
    process.exit(1);
  }
}

const mainJs = readFileSync("apps/explorer-desktop/ui/main.js", "utf8");
if (!mainJs.includes("sandbox_depth_host_status")) {
  console.error("verify-c4-deepening-d100: UI must call sandbox_depth_host_status");
  process.exit(1);
}

execSync("node scripts/verify-c4-sandbox-competitor.mjs", { stdio: "inherit" });
execSync("cargo test -p lertiva-core c4_sandbox --quiet", { stdio: "inherit" });

console.log("verify-c4-deepening-d100: ok (ölçek D sandbox %100)");

#!/usr/bin/env node
/**
 * C6 ölçek D %100 — Lertiva entegrasyon derinlik (secret yok).
 */
import { existsSync, readFileSync } from "node:fs";
import { execSync } from "node:child_process";

for (const p of [
  "docs/LERTIVA_COMPETITOR_D100.md",
  "crates/lertiva-bridge/src/lertiva_integration_depth.rs",
  "docs/LERTIVA_COMPETITOR_PARITY.md",
  "docs/LERTIVA_PRODUCT_B6.md",
]) {
  if (!existsSync(p)) {
    console.error(`verify-c6-deepening-d100: missing ${p}`);
    process.exit(1);
  }
}

const depth = readFileSync(
  "crates/lertiva-bridge/src/lertiva_integration_depth.rs",
  "utf8"
);
for (const needle of [
  "D100_LERTIVA_SURFACES",
  "c6_lertiva_depth_competitor_gate",
  "lertiva_integration_depth_host_status",
]) {
  if (!depth.includes(needle)) {
    console.error(`verify-c6-deepening-d100: depth missing ${needle}`);
    process.exit(1);
  }
}

const mainJs = readFileSync("apps/explorer-desktop/ui/main.js", "utf8");
if (!mainJs.includes("lertiva_integration_depth_host_status")) {
  console.error(
    "verify-c6-deepening-d100: UI must call lertiva_integration_depth_host_status"
  );
  process.exit(1);
}

execSync("node scripts/verify-c6-lertiva-competitor.mjs", { stdio: "inherit" });
execSync("cargo test -p lertiva-bridge c6_lertiva --quiet", { stdio: "inherit" });

console.log("verify-c6-deepening-d100: ok (ölçek D Lertiva %100)");

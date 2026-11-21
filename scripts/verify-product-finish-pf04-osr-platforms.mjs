#!/usr/bin/env node
import { readFileSync } from "node:fs";
import { execSync } from "node:child_process";

const matrix = readFileSync("docs/OSR_HARDWARE_MATRIX.md", "utf8");
for (const row of ["R1", "R2", "R3", "R3w", "verified"]) {
  if (!matrix.includes(row)) {
    console.error(`verify-product-finish-pf04-osr-platforms: matrix missing ${row}`);
    process.exit(1);
  }
}

console.log("[pf04-osr-platforms] roster=macos,windows,linux (CPF-2R-9)");
execSync("bash scripts/run-osr-macos-beta-smoke.sh", { stdio: "inherit" });
execSync("bash scripts/run-osr-windows-beta-smoke.sh", { stdio: "inherit" });
execSync("bash scripts/run-osr-e2e-wired-smoke.sh", { stdio: "inherit" });
console.log("verify-product-finish-pf04-osr-platforms: ok");

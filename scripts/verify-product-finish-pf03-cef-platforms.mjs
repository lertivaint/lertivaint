#!/usr/bin/env node
import { readFileSync } from "node:fs";
import { execSync } from "node:child_process";

const matrix = readFileSync("docs/CEF_BINARY_MATRIX.md", "utf8");
for (const platform of ["Linux x86_64", "macOS arm64", "Win x64"]) {
  if (!matrix.includes(platform)) {
    console.error(`verify-product-finish-pf03-cef-platforms: missing row ${platform}`);
    process.exit(1);
  }
}
if (matrix.includes("| (plan) |")) {
  console.error("verify-product-finish-pf03-cef-platforms: remove (plan) rows from CEF matrix");
  process.exit(1);
}

execSync("bash scripts/run-cef-macos-native-smoke.sh", { stdio: "inherit" });
execSync("bash scripts/run-cef-windows-native-smoke.sh", { stdio: "inherit" });
execSync("bash scripts/run-cef-linux-native-smoke.sh", { stdio: "inherit" });
console.log("verify-product-finish-pf03-cef-platforms: ok");

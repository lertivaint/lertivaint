#!/usr/bin/env node
/** B3 — Linux x86_64 CEF smoke (mock + isteğe bağlı native). */
import { readFileSync } from "node:fs";
import { execSync } from "node:child_process";

const matrix = readFileSync("docs/CEF_BINARY_MATRIX.md", "utf8");
if (!matrix.includes("Linux x86_64")) {
  console.error("verify-b3-cef-linux-smoke: missing Linux x86_64 in CEF_BINARY_MATRIX");
  process.exit(1);
}

execSync("bash scripts/run-cef-linux-native-smoke.sh", { stdio: "inherit" });
console.log("verify-b3-cef-linux-smoke: ok");
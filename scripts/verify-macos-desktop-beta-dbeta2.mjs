#!/usr/bin/env node
/**
 * Dβ2 — macOS desktop beta CEF yolu (doküman + script sözleşmesi; CI macOS CEF binary içermez).
 */
import { existsSync, readFileSync } from "node:fs";
import { execSync } from "node:child_process";

const required = [
  "docs/MACOS_DESKTOP_BETA.md",
  "docs/MACOS_BETA_SITES.md",
  "docs/CEF_BUILD.md",
  "docs/CEF_BINARY_MATRIX.md",
  "scripts/run-cef-macos-native-smoke.sh",
  "native/cef_osr_shim/CMakeLists.txt",
];

for (const p of required) {
  if (!existsSync(p)) {
    console.error(`verify-macos-desktop-beta-dbeta2: missing ${p}`);
    process.exit(1);
  }
}

const matrix = readFileSync("docs/CEF_BINARY_MATRIX.md", "utf8");
if (!matrix.includes("macOS arm64") || !matrix.includes("132.3.2+g4997b2f+chromium-132.0.6834.161")) {
  console.error("verify-macos-desktop-beta-dbeta2: CEF_BINARY_MATRIX macOS arm64 pin missing");
  process.exit(1);
}

const cmake = readFileSync("native/cef_osr_shim/CMakeLists.txt", "utf8");
if (!cmake.includes("APPLE") || !cmake.includes("Chromium Embedded Framework")) {
  console.error("verify-macos-desktop-beta-dbeta2: CMake must link CEF framework on macOS");
  process.exit(1);
}

const buildShim = readFileSync("scripts/build-cef-osr-shim.mjs", "utf8");
if (!buildShim.includes(".dylib")) {
  console.error("verify-macos-desktop-beta-dbeta2: shim build must document macOS dylib");
  process.exit(1);
}

execSync("bash scripts/run-cef-macos-native-smoke.sh", { stdio: "inherit" });

console.log("verify-macos-desktop-beta-dbeta2: ok");

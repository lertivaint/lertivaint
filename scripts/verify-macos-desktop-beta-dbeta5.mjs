#!/usr/bin/env node
import { existsSync, readFileSync } from "node:fs";
import { execSync } from "node:child_process";

for (const p of [
  "scripts/build-tauri-bundle.sh",
  "scripts/stage-macos-cef-for-bundle.sh",
  "docs/TAURI_BUNDLE.md",
]) {
  if (!existsSync(p)) {
    console.error(`verify-macos-desktop-beta-dbeta5: missing ${p}`);
    process.exit(1);
  }
}

const beta = readFileSync("docs/MACOS_DESKTOP_BETA.md", "utf8");
if (!beta.includes("build-tauri-bundle") && !beta.includes("TAURI_BUNDLES")) {
  console.error("verify-macos-desktop-beta-dbeta5: MACOS_DESKTOP_BETA must reference tauri bundle");
  process.exit(1);
}

execSync("bash scripts/stage-macos-cef-for-bundle.sh", { stdio: "inherit" });
console.log("verify-macos-desktop-beta-dbeta5: ok");

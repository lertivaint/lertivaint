#!/usr/bin/env node
import { readFileSync, existsSync } from "node:fs";

const confPath = "apps/explorer-desktop/src-tauri/tauri.conf.json";
const conf = JSON.parse(readFileSync(confPath, "utf8"));

if (conf.bundle?.createUpdaterArtifacts !== true) {
  console.error("[tauri-bundle] expected bundle.createUpdaterArtifacts === true");
  process.exit(1);
}

if (conf.bundle?.active !== true) {
  console.error("[tauri-bundle] expected bundle.active === true");
  process.exit(1);
}

for (const script of [
  "scripts/notarize-macos-artifact.sh",
  "scripts/build-tauri-bundle.sh",
  "docs/NOTARIZATION.md",
  "docs/TAURI_BUNDLE.md",
]) {
  if (!existsSync(script)) {
    console.error(`[tauri-bundle] missing ${script}`);
    process.exit(1);
  }
}

const release = readFileSync(".github/workflows/release.yml", "utf8");
for (const needle of [
  "notarize-macos-artifact",
  "build-tauri-bundle",
  "TAURI_BUNDLES: nsis",
  "TAURI_BUNDLES: app,dmg",
]) {
  if (!release.includes(needle)) {
    console.error(`[tauri-bundle] release.yml missing ${needle}`);
    process.exit(1);
  }
}

console.log("[tauri-bundle] config OK");

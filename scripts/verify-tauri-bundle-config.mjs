#!/usr/bin/env node
import { readFileSync, existsSync } from "node:fs";

const confPath = "apps/explorer-desktop/src-tauri/tauri.conf.json";
const conf = JSON.parse(readFileSync(confPath, "utf8"));

if (conf.bundle?.createUpdaterArtifacts !== true) {
  console.error("[tauri-bundle] expected bundle.createUpdaterArtifacts === true");
  process.exit(1);
}

for (const script of [
  "scripts/notarize-macos-artifact.sh",
  "docs/NOTARIZATION.md",
]) {
  if (!existsSync(script)) {
    console.error(`[tauri-bundle] missing ${script}`);
    process.exit(1);
  }
}

const release = readFileSync(".github/workflows/release.yml", "utf8");
if (!release.includes("notarize-macos-artifact")) {
  console.error("[tauri-bundle] release.yml missing notarize step");
  process.exit(1);
}

console.log("[tauri-bundle] config OK");

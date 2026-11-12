#!/usr/bin/env node
import { execSync } from "node:child_process";
import { existsSync, readFileSync } from "node:fs";

const required = [
  "docs/DISTRIBUTION_PRODUCTION.md",
  "docs/SIGNED_RELEASE.md",
  "docs/RELEASE_CHANNEL.md",
  "docs/UPDATER.md",
  "scripts/notarize-macos-artifact.sh",
  ".github/workflows/release.yml",
];

for (const p of required) {
  if (!existsSync(p)) {
    console.error(`verify-e7-distribution: missing ${p}`);
    process.exit(1);
  }
}

const wf = readFileSync(".github/workflows/release.yml", "utf8");
for (const job of ["desktop-linux", "desktop-windows", "desktop-macos", "publish"]) {
  if (!wf.includes(`${job}:`)) {
    console.error(`verify-e7-distribution: release.yml missing job ${job}`);
    process.exit(1);
  }
}
for (const needle of ["notarize-macos-artifact", "finalize-updater-manifest", "hash-release-artifacts"]) {
  if (!wf.includes(needle)) {
    console.error(`verify-e7-distribution: release.yml missing ${needle}`);
    process.exit(1);
  }
}

execSync("node scripts/verify-signed-release-docs.mjs", { stdio: "inherit" });
execSync("node scripts/verify-updater-config.mjs", { stdio: "inherit" });
execSync("cargo test -p lertiva-core distribution -q", { stdio: "inherit" });

const desktop = readFileSync("apps/explorer-desktop/src-tauri/src/lib.rs", "utf8");
if (!desktop.includes("distribution_production_gate")) {
  console.error("verify-e7-distribution: missing Tauri distribution_production_gate");
  process.exit(1);
}

console.log("verify-e7-distribution: ok");

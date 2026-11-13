#!/usr/bin/env node
import { existsSync, readFileSync } from "node:fs";

for (const p of [
  "scripts/sign-macos-artifact.sh",
  "scripts/sign-macos-app-bundle.sh",
  "scripts/notarize-macos-artifact.sh",
  "docs/SIGNED_RELEASE.md",
  "docs/NOTARIZATION.md",
  ".github/workflows/release.yml",
]) {
  if (!existsSync(p)) {
    console.error(`verify-macos-desktop-beta-dbeta6: missing ${p}`);
    process.exit(1);
  }
}

const wf = readFileSync(".github/workflows/release.yml", "utf8");
for (const needle of ["desktop-macos", "notarize-macos", "APPLE_CERTIFICATE"]) {
  if (!wf.includes(needle)) {
    console.error(`verify-macos-desktop-beta-dbeta6: release.yml missing ${needle}`);
    process.exit(1);
  }
}

const beta = readFileSync("docs/MACOS_DESKTOP_BETA.md", "utf8");
if (!beta.includes("SIGNED_RELEASE")) {
  console.error("verify-macos-desktop-beta-dbeta6: beta doc must link signing");
  process.exit(1);
}

console.log("verify-macos-desktop-beta-dbeta6: ok");

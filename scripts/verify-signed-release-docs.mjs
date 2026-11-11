#!/usr/bin/env node
import { readFileSync, existsSync } from "node:fs";

const required = [
  "docs/SIGNED_RELEASE.md",
  "docs/RELEASE_CHANNEL.md",
  ".github/workflows/release.yml",
  "scripts/sign-windows-artifact.ps1",
  "scripts/sign-macos-artifact.sh",
  "scripts/hash-release-artifacts.mjs",
  "scripts/finalize-updater-manifest.mjs",
];

const secretNames = [
  "WINDOWS_CERTIFICATE_BASE64",
  "APPLE_CERTIFICATE_BASE64",
  "APPLE_SIGNING_IDENTITY",
  "UPDATER_SIGNING_PRIVATE_KEY",
];

for (const p of required) {
  if (!existsSync(p)) {
    console.error(`[signed-release] missing ${p}`);
    process.exit(1);
  }
}

const doc = readFileSync("docs/SIGNED_RELEASE.md", "utf8");
const missing = secretNames.filter((s) => !doc.includes(s));
if (missing.length) {
  console.error("[signed-release] SIGNED_RELEASE.md missing secrets:", missing.join(", "));
  process.exit(1);
}

const wf = readFileSync(".github/workflows/release.yml", "utf8");
if (!wf.includes("desktop-windows") || !wf.includes("desktop-macos")) {
  console.error("[signed-release] release.yml must define desktop-windows and desktop-macos jobs");
  process.exit(1);
}

for (const needle of ["sign-windows-artifact", "sign-macos-artifact", "hash-release-artifacts"]) {
  if (!wf.includes(needle)) {
    console.error(`[signed-release] release.yml missing step referencing ${needle}`);
    process.exit(1);
  }
}

console.log("[signed-release] docs + workflow OK");

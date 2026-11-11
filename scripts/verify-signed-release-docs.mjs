#!/usr/bin/env node
import { readFileSync, existsSync } from "node:fs";

const required = [
  "docs/SIGNED_RELEASE.md",
  "docs/RELEASE_CHANNEL.md",
  ".github/workflows/release.yml",
];

const secretNames = [
  "WINDOWS_CERTIFICATE_BASE64",
  "APPLE_CERTIFICATE_BASE64",
  "APPLE_SIGNING_IDENTITY",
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

console.log("[signed-release] docs + workflow OK");

#!/usr/bin/env node
import { existsSync, readFileSync } from "node:fs";

const required = [
  "docs/VITRIN_MACOS_PIPELINE.md",
  "scripts/package-macos-unsigned-dmg.sh",
  "scripts/publish-vitrin-macos-unsigned.sh",
  "scripts/explorer-publish-preflight.sh",
  "scripts/mac-vitrin-publish-auto.sh",
  "scripts/verify-explorer-toolbar-contract.mjs",
  "scripts/run-explorer-ui-gate.sh",
  "e2e/explorer-toolbar-smoke.spec.mjs",
  "scripts/publish-vitrin-macos-from-dmg.sh",
  "scripts/stage-vitrin-macos-release.mjs",
  "scripts/stage-vitrin-release-manifest.mjs",
  "scripts/deploy-lertivault-xyz.sh",
];

for (const p of required) {
  if (!existsSync(p)) {
    console.error(`verify-vitrin-macos-pipeline: missing ${p}`);
    process.exit(1);
  }
}

const doc = readFileSync("docs/VITRIN_MACOS_PIPELINE.md", "utf8");
if (!doc.includes("GitHub şart değil") || !doc.includes("publish-vitrin-macos-unsigned.sh")) {
  console.error("verify-vitrin-macos-pipeline: doc incomplete");
  process.exit(1);
}

console.log("verify-vitrin-macos-pipeline: ok (bizim vitrin hattı tanımlı)");
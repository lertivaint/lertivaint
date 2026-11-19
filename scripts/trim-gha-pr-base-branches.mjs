#!/usr/bin/env node
/**
 * GitHub Actions: çok uzun pull_request.branches listesi startup_failure üretebilir.
 * PR hedef dallarını main + cursor/** glob ile sabitler.
 */
import { readFileSync, writeFileSync } from "node:fs";

const WORKFLOWS = [
  ".github/workflows/check.yml",
  ".github/workflows/rust.yml",
  ".github/workflows/rust-matrix.yml",
  ".github/workflows/web-compat.yml",
  ".github/workflows/codeql.yml",
  ".github/workflows/dependency-audit.yml",
];

const block = [
  "  pull_request:",
  "    branches:",
  "      - main",
  '      - "cursor/**"',
  "",
].join("\n");

for (const path of WORKFLOWS) {
  let text = readFileSync(path, "utf8");
  const replaced = text.replace(
    /  pull_request:\s*\n    branches:\s*\n(?:      - .+\n)+/,
    `${block}\n`,
  );
  if (replaced === text) {
    console.error(`trim-gha: no pull_request.branches block in ${path}`);
    process.exit(1);
  }
  writeFileSync(path, replaced);
  console.log(`trim-gha: ${path} → main + cursor/**`);
}
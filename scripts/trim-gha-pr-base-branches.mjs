#!/usr/bin/env node
/**
 * GitHub Actions: çok uzun pull_request.branches listesi startup_failure üretebilir.
 * PR hedef dallarını tutarlı küçük kümeye indirir.
 */
import { readFileSync, writeFileSync } from "node:fs";

const MAX_BRANCH_LINES = 24;
const ALLOWED = [
  "main",
  "cursor/gha-hotfix-dispatch-7ba5",
  "cursor/vitrin-macos-ci-publish-7ba5",
  "cursor/program-e1-e13-integration-7ba5",
  "cursor/product-development-wave-1-7ba5",
];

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
  ...ALLOWED.map((b) => `      - ${b}`),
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
  const count = (replaced.match(/pull_request:\s*\n    branches:\s*\n(?:      - .+\n)+/)?.[0] ?? "")
    .split("\n")
    .filter((l) => l.trim().startsWith("-")).length;
  if (count > MAX_BRANCH_LINES) {
    console.error(`trim-gha: ${path} still has ${count} branches`);
    process.exit(1);
  }
  writeFileSync(path, replaced);
  console.log(`trim-gha: ${path} → ${ALLOWED.length} base branches`);
}
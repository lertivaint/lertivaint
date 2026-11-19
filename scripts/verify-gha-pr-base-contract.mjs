#!/usr/bin/env node
/**
 * PR CI workflows must use a small pull_request.branches filter (main + cursor/**).
 * Long explicit branch lists break GitHub Actions workflow loading (BuildFailed).
 */
import { existsSync, readFileSync } from "node:fs";

const WORKFLOWS = [
  "check.yml",
  "rust.yml",
  "web-compat.yml",
  "rust-matrix.yml",
  "codeql.yml",
  "dependency-audit.yml",
];

const MAX_LINES = 8;

for (const wf of WORKFLOWS) {
  const path = `.github/workflows/${wf}`;
  if (!existsSync(path)) {
    console.error(`verify-gha-pr-base-contract: missing ${path}`);
    process.exit(1);
  }
  const text = readFileSync(path, "utf8");
  const block = text.match(
    /pull_request:\s*\n    branches:\s*\n((?:      - .+\n)+)/,
  )?.[1];
  if (!block) {
    console.error(`verify-gha-pr-base-contract: ${wf} missing pull_request.branches`);
    process.exit(1);
  }
  const lines = block.split("\n").filter((l) => l.trim().startsWith("-"));
  if (lines.length > MAX_LINES) {
    console.error(
      `verify-gha-pr-base-contract: ${wf} has ${lines.length} PR bases (max ${MAX_LINES})`,
    );
    process.exit(1);
  }
  if (!block.includes("- main") || !block.includes("cursor/**")) {
    console.error(
      `verify-gha-pr-base-contract: ${wf} must list main and cursor/** under pull_request.branches`,
    );
    process.exit(1);
  }
}

console.log("verify-gha-pr-base-contract: ok");
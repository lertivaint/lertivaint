#!/usr/bin/env node
import { existsSync, readFileSync } from "node:fs";
import { execSync } from "node:child_process";

const branches = [
  "cursor/shell-chrome-p50-s205-7ba5",
  "cursor/shell-chrome-p50-s206-7ba5",
  "cursor/shell-chrome-p50-merge-7ba5",
  "cursor/shell-chrome-p50-s207-7ba5",
];
if (!existsSync("docs/SHELL_CHROME_P50_MERGE.md")) process.exit(1);
execSync("node scripts/verify-gha-pr-base-contract.mjs", { stdio: "inherit" });
if (!readFileSync("docs/MERGE_DEPLOY_GATE.md", "utf8").includes("shell-chrome-p50")) process.exit(1);
if (!readFileSync("docs/SHELL_COMPETITOR_PARITY.md", "utf8").includes("verify-shell-chrome-program-complete")) {
  process.exit(1);
}
execSync("cargo test -p lertiva-shell s207_ --quiet", { stdio: "inherit" });
execSync("node scripts/verify-shell-chrome-p50-s205.mjs", { stdio: "inherit" });
execSync("node scripts/verify-shell-chrome-p50-s206.mjs", { stdio: "inherit" });
execSync("node scripts/verify-shell-chrome-p49-merge.mjs", { stdio: "inherit" });
console.log("verify-shell-chrome-p50-merge: ok");
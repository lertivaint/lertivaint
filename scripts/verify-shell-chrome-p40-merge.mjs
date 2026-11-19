#!/usr/bin/env node
import { existsSync, readFileSync } from "node:fs";
import { execSync } from "node:child_process";

const branches = [
  "cursor/shell-chrome-p40-s176-7ba5",
  "cursor/shell-chrome-p40-merge-7ba5",
  "cursor/shell-chrome-p40-s177-7ba5",
];
if (!existsSync("docs/SHELL_CHROME_P40_MERGE.md")) process.exit(1);
execSync("node scripts/verify-gha-pr-base-contract.mjs", { stdio: "inherit" });
if (!readFileSync("docs/MERGE_DEPLOY_GATE.md", "utf8").includes("shell-chrome-p40")) process.exit(1);
execSync("cargo test -p lertiva-shell s177_ --quiet", { stdio: "inherit" });
execSync("node scripts/verify-shell-chrome-p40-s175.mjs", { stdio: "inherit" });
execSync("node scripts/verify-shell-chrome-p40-s176.mjs", { stdio: "inherit" });
console.log("verify-shell-chrome-p40-merge: ok");
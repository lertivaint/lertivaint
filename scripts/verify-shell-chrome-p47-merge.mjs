#!/usr/bin/env node
import { existsSync, readFileSync } from "node:fs";
import { execSync } from "node:child_process";

const branches = [
  "cursor/shell-chrome-p47-s197-7ba5",
  "cursor/shell-chrome-p47-merge-7ba5",
  "cursor/shell-chrome-p47-s198-7ba5",
];
if (!existsSync("docs/SHELL_CHROME_P47_MERGE.md")) process.exit(1);
execSync("node scripts/verify-gha-pr-base-contract.mjs", { stdio: "inherit" });
if (!readFileSync("docs/MERGE_DEPLOY_GATE.md", "utf8").includes("shell-chrome-p47")) process.exit(1);
execSync("cargo test -p lertiva-shell s198_ --quiet", { stdio: "inherit" });
execSync("node scripts/verify-shell-chrome-p47-s196.mjs", { stdio: "inherit" });
execSync("node scripts/verify-shell-chrome-p47-s197.mjs", { stdio: "inherit" });
execSync("node scripts/verify-shell-chrome-p46-merge.mjs", { stdio: "inherit" });
console.log("verify-shell-chrome-p47-merge: ok");
#!/usr/bin/env node
import { existsSync, readFileSync } from "node:fs";
import { execSync } from "node:child_process";

const branches = [
  "cursor/shell-chrome-p45-s191-7ba5",
  "cursor/shell-chrome-p45-merge-7ba5",
  "cursor/shell-chrome-p45-s192-7ba5",
];
if (!existsSync("docs/SHELL_CHROME_P45_MERGE.md")) process.exit(1);
execSync("node scripts/verify-gha-pr-base-contract.mjs", { stdio: "inherit" });
if (!readFileSync("docs/MERGE_DEPLOY_GATE.md", "utf8").includes("shell-chrome-p45")) process.exit(1);
execSync("cargo test -p lertiva-shell s192_ --quiet", { stdio: "inherit" });
execSync("node scripts/verify-shell-chrome-p45-s190.mjs", { stdio: "inherit" });
execSync("node scripts/verify-shell-chrome-p45-s191.mjs", { stdio: "inherit" });
execSync("node scripts/verify-shell-chrome-p44-merge.mjs", { stdio: "inherit" });
console.log("verify-shell-chrome-p45-merge: ok");
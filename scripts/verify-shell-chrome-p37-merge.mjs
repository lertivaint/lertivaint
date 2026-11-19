#!/usr/bin/env node
import { existsSync, readFileSync } from "node:fs";
import { execSync } from "node:child_process";

const branches = [
  "cursor/shell-chrome-p37-s167-7ba5",
  "cursor/shell-chrome-p37-merge-7ba5",
  "cursor/shell-chrome-p37-s168-7ba5",
];
if (!existsSync("docs/SHELL_CHROME_P37_MERGE.md")) process.exit(1);
execSync("node scripts/verify-gha-pr-base-contract.mjs", { stdio: "inherit" });
if (!readFileSync("docs/MERGE_DEPLOY_GATE.md", "utf8").includes("shell-chrome-p37")) process.exit(1);
execSync("cargo test -p lertiva-shell s168_ --quiet", { stdio: "inherit" });
execSync("node scripts/verify-shell-chrome-p37-s166.mjs", { stdio: "inherit" });
execSync("node scripts/verify-shell-chrome-p37-s167.mjs", { stdio: "inherit" });
console.log("verify-shell-chrome-p37-merge: ok");
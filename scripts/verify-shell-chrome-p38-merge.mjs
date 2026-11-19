#!/usr/bin/env node
import { existsSync, readFileSync } from "node:fs";
import { execSync } from "node:child_process";

const branches = [
  "cursor/shell-chrome-p38-s170-7ba5",
  "cursor/shell-chrome-p38-merge-7ba5",
  "cursor/shell-chrome-p38-s171-7ba5",
];
if (!existsSync("docs/SHELL_CHROME_P38_MERGE.md")) process.exit(1);
execSync("node scripts/verify-gha-pr-base-contract.mjs", { stdio: "inherit" });
if (!readFileSync("docs/MERGE_DEPLOY_GATE.md", "utf8").includes("shell-chrome-p38")) process.exit(1);
execSync("cargo test -p lertiva-shell s171_ --quiet", { stdio: "inherit" });
execSync("node scripts/verify-shell-chrome-p38-s169.mjs", { stdio: "inherit" });
execSync("node scripts/verify-shell-chrome-p38-s170.mjs", { stdio: "inherit" });
console.log("verify-shell-chrome-p38-merge: ok");
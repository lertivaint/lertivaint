#!/usr/bin/env node
import { existsSync, readFileSync } from "node:fs";
import { execSync } from "node:child_process";

const branches = [
  "cursor/shell-chrome-p41-s179-7ba5",
  "cursor/shell-chrome-p41-merge-7ba5",
  "cursor/shell-chrome-p41-s180-7ba5",
];
if (!existsSync("docs/SHELL_CHROME_P41_MERGE.md")) process.exit(1);
execSync("node scripts/verify-gha-pr-base-contract.mjs", { stdio: "inherit" });
if (!readFileSync("docs/MERGE_DEPLOY_GATE.md", "utf8").includes("shell-chrome-p41")) process.exit(1);
execSync("cargo test -p lertiva-shell s180_ --quiet", { stdio: "inherit" });
execSync("node scripts/verify-shell-chrome-p41-s178.mjs", { stdio: "inherit" });
execSync("node scripts/verify-shell-chrome-p41-s179.mjs", { stdio: "inherit" });
execSync("node scripts/verify-shell-chrome-p40-merge.mjs", { stdio: "inherit" });
console.log("verify-shell-chrome-p41-merge: ok");
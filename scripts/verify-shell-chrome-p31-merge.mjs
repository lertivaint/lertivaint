#!/usr/bin/env node
import { existsSync, readFileSync } from "node:fs";
import { execSync } from "node:child_process";

const tip = "cursor/shell-chrome-p31-s149-7ba5";
const merge = "cursor/shell-chrome-p31-merge-7ba5";
const gate = "cursor/shell-chrome-p31-s150-7ba5";
if (!existsSync("docs/SHELL_CHROME_P31_MERGE.md")) process.exit(1);
for (const wf of ["check.yml", "rust.yml", "web-compat.yml", "rust-matrix.yml"]) {
  for (const b of [tip, merge, gate]) {
    if (!readFileSync(`.github/workflows/${wf}`, "utf8").includes(b)) process.exit(1);
  }
}
if (!readFileSync("docs/MERGE_DEPLOY_GATE.md", "utf8").includes("shell-chrome-p31")) process.exit(1);
execSync("cargo test -p lertiva-shell s150_ --quiet", { stdio: "inherit" });
execSync("node scripts/verify-shell-chrome-p31-option-a.mjs", { stdio: "inherit" });
console.log("verify-shell-chrome-p31-merge: ok");
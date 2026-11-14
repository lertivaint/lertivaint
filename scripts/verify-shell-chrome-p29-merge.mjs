#!/usr/bin/env node
import { existsSync, readFileSync } from "node:fs";
import { execSync } from "node:child_process";

const tip = "cursor/shell-chrome-p29-s143-7ba5";
const merge = "cursor/shell-chrome-p29-merge-7ba5";
const gate = "cursor/shell-chrome-p29-s144-7ba5";
if (!existsSync("docs/SHELL_CHROME_P29_MERGE.md")) process.exit(1);
const mergeDoc = readFileSync("docs/SHELL_CHROME_P29_MERGE.md", "utf8");
for (const b of [tip, merge, "cursor/shell-chrome-p29-s142-7ba5"]) {
  if (!mergeDoc.includes(b)) process.exit(1);
}
for (const wf of ["check.yml", "rust.yml", "web-compat.yml", "rust-matrix.yml"]) {
  const text = readFileSync(`.github/workflows/${wf}`, "utf8");
  for (const branch of [tip, merge, gate]) {
    if (!text.includes(branch)) process.exit(1);
  }
}
if (!readFileSync("docs/MERGE_DEPLOY_GATE.md", "utf8").includes("shell-chrome-p29")) process.exit(1);
execSync("cargo test -p lertiva-shell s144_ --quiet", { stdio: "inherit" });
for (const s of [142, 143]) execSync(`node scripts/verify-shell-chrome-p29-s${s}.mjs`, { stdio: "inherit" });
console.log("verify-shell-chrome-p29-merge: ok");
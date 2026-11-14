#!/usr/bin/env node
import { existsSync, readFileSync } from "node:fs";
import { execSync } from "node:child_process";

const tip = "cursor/shell-chrome-p30-s146-7ba5";
const merge = "cursor/shell-chrome-p30-merge-7ba5";
const gate = "cursor/shell-chrome-p30-s147-7ba5";
if (!existsSync("docs/SHELL_CHROME_P30_MERGE.md")) process.exit(1);
for (const wf of ["check.yml", "rust.yml", "web-compat.yml", "rust-matrix.yml"]) {
  const text = readFileSync(`.github/workflows/${wf}`, "utf8");
  for (const b of [tip, merge, gate]) if (!text.includes(b)) process.exit(1);
}
if (!readFileSync("docs/MERGE_DEPLOY_GATE.md", "utf8").includes("shell-chrome-p30")) process.exit(1);
execSync("cargo test -p lertiva-shell s147_ --quiet", { stdio: "inherit" });
execSync("node scripts/verify-shell-chrome-p30-s145.mjs", { stdio: "inherit" });
execSync("node scripts/verify-shell-chrome-p30-s146.mjs", { stdio: "inherit" });
console.log("verify-shell-chrome-p30-merge: ok");
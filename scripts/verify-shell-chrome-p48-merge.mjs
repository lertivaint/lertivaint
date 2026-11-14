#!/usr/bin/env node
import { existsSync, readFileSync } from "node:fs";
import { execSync } from "node:child_process";

const branches = [
  "cursor/shell-chrome-p48-s199-7ba5",
  "cursor/shell-chrome-p48-s200-7ba5",
  "cursor/shell-chrome-p48-merge-7ba5",
  "cursor/shell-chrome-p48-s201-7ba5",
];
if (!existsSync("docs/SHELL_CHROME_P48_MERGE.md")) process.exit(1);
for (const wf of ["check.yml", "rust.yml", "web-compat.yml", "rust-matrix.yml"]) {
  const t = readFileSync(`.github/workflows/${wf}`, "utf8");
  for (const b of branches) if (!t.includes(b)) process.exit(1);
}
if (!readFileSync("docs/MERGE_DEPLOY_GATE.md", "utf8").includes("shell-chrome-p48")) process.exit(1);
execSync("cargo test -p lertiva-shell s201_ --quiet", { stdio: "inherit" });
execSync("node scripts/verify-shell-chrome-p48-s199.mjs", { stdio: "inherit" });
execSync("node scripts/verify-shell-chrome-p48-s200.mjs", { stdio: "inherit" });
execSync("node scripts/verify-shell-chrome-p47-merge.mjs", { stdio: "inherit" });
console.log("verify-shell-chrome-p48-merge: ok");
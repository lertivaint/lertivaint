#!/usr/bin/env node
import { existsSync, readFileSync } from "node:fs";
import { execSync } from "node:child_process";

const branches = [
  "cursor/shell-chrome-p49-s202-7ba5",
  "cursor/shell-chrome-p49-s203-7ba5",
  "cursor/shell-chrome-p49-merge-7ba5",
  "cursor/shell-chrome-p49-s204-7ba5",
];
if (!existsSync("docs/SHELL_CHROME_P49_MERGE.md")) process.exit(1);
for (const wf of ["check.yml", "rust.yml", "web-compat.yml", "rust-matrix.yml"]) {
  const t = readFileSync(`.github/workflows/${wf}`, "utf8");
  for (const b of branches) if (!t.includes(b)) process.exit(1);
}
if (!readFileSync("docs/MERGE_DEPLOY_GATE.md", "utf8").includes("shell-chrome-p49")) process.exit(1);
execSync("cargo test -p lertiva-shell s204_ --quiet", { stdio: "inherit" });
execSync("node scripts/verify-shell-chrome-p49-s202.mjs", { stdio: "inherit" });
execSync("node scripts/verify-shell-chrome-p49-s203.mjs", { stdio: "inherit" });
execSync("node scripts/verify-shell-chrome-p48-merge.mjs", { stdio: "inherit" });
console.log("verify-shell-chrome-p49-merge: ok");
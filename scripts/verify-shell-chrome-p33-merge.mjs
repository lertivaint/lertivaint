#!/usr/bin/env node
import { existsSync, readFileSync } from "node:fs";
import { execSync } from "node:child_process";

const branches = [
  "cursor/shell-chrome-p33-s155-7ba5",
  "cursor/shell-chrome-p33-merge-7ba5",
  "cursor/shell-chrome-p33-s156-7ba5",
];
if (!existsSync("docs/SHELL_CHROME_P33_MERGE.md")) process.exit(1);
for (const wf of ["check.yml", "rust.yml", "web-compat.yml", "rust-matrix.yml"]) {
  const t = readFileSync(`.github/workflows/${wf}`, "utf8");
  for (const b of branches) if (!t.includes(b)) process.exit(1);
}
if (!readFileSync("docs/MERGE_DEPLOY_GATE.md", "utf8").includes("shell-chrome-p33")) process.exit(1);
execSync("cargo test -p lertiva-shell s156_ --quiet", { stdio: "inherit" });
execSync("node scripts/verify-shell-chrome-p33-s154.mjs", { stdio: "inherit" });
execSync("node scripts/verify-shell-chrome-p33-s155.mjs", { stdio: "inherit" });
console.log("verify-shell-chrome-p33-merge: ok");
#!/usr/bin/env node
/**
 * S129 — Chrome P24 merge kapısı.
 */
import { existsSync, readFileSync } from "node:fs";
import { execSync } from "node:child_process";

const tipBranch = "cursor/shell-chrome-p24-s128-7ba5";
const mergeBranch = "cursor/shell-chrome-p24-merge-7ba5";
const gateBranch = "cursor/shell-chrome-p24-s129-7ba5";

if (!existsSync("docs/SHELL_CHROME_P24_MERGE.md")) {
  console.error("verify-shell-chrome-p24-merge: missing merge doc");
  process.exit(1);
}
const mergeDoc = readFileSync("docs/SHELL_CHROME_P24_MERGE.md", "utf8");
for (const needle of [
  "#722",
  "#721",
  tipBranch,
  mergeBranch,
  "verify-shell-chrome-p24-merge.mjs",
]) {
  if (!mergeDoc.includes(needle)) {
    console.error(`verify-shell-chrome-p24-merge: doc missing ${needle}`);
    process.exit(1);
  }
}

for (const wf of ["check.yml", "rust.yml", "web-compat.yml", "rust-matrix.yml"]) {
  const text = readFileSync(`.github/workflows/${wf}`, "utf8");
  for (const branch of [tipBranch, mergeBranch, gateBranch]) {
    if (!text.includes(branch)) {
      console.error(`verify-shell-chrome-p24-merge: ${wf} missing ${branch}`);
      process.exit(1);
    }
  }
}

const deploy = readFileSync("docs/MERGE_DEPLOY_GATE.md", "utf8");
if (!deploy.includes("shell-chrome-p24")) {
  console.error("verify-shell-chrome-p24-merge: MERGE_DEPLOY_GATE must cite chrome P24");
  process.exit(1);
}

execSync("cargo test -p lertiva-shell s129_ --quiet", { stdio: "inherit" });
for (const slice of [127, 128]) {
  execSync(`node scripts/verify-shell-chrome-p24-s${slice}.mjs`, { stdio: "inherit" });
}

console.log("verify-shell-chrome-p24-merge: ok");

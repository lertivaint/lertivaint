#!/usr/bin/env node
/**
 * S55 — Chrome P6 merge kapısı.
 */
import { existsSync, readFileSync } from "node:fs";
import { execSync } from "node:child_process";

const tipBranch = "cursor/shell-chrome-p6-s54-7ba5";
const mergeBranch = "cursor/shell-chrome-p6-merge-7ba5";
const gateBranch = "cursor/shell-chrome-p6-s55-7ba5";

if (!existsSync("docs/SHELL_CHROME_P6_MERGE.md")) {
  console.error("verify-shell-chrome-p6-merge: missing merge doc");
  process.exit(1);
}
const mergeDoc = readFileSync("docs/SHELL_CHROME_P6_MERGE.md", "utf8");
for (const needle of [
  "#629",
  "#627",
  tipBranch,
  mergeBranch,
  "verify-shell-chrome-p6-merge.mjs",
]) {
  if (!mergeDoc.includes(needle)) {
    console.error(`verify-shell-chrome-p6-merge: doc missing ${needle}`);
    process.exit(1);
  }
}

for (const wf of ["check.yml", "rust.yml", "web-compat.yml", "rust-matrix.yml"]) {
  const text = readFileSync(`.github/workflows/${wf}`, "utf8");
  for (const branch of [tipBranch, mergeBranch, gateBranch]) {
    if (!text.includes(branch)) {
      console.error(`verify-shell-chrome-p6-merge: ${wf} missing ${branch}`);
      process.exit(1);
    }
  }
}

const deploy = readFileSync("docs/MERGE_DEPLOY_GATE.md", "utf8");
if (!deploy.includes("shell-chrome-p6")) {
  console.error("verify-shell-chrome-p6-merge: MERGE_DEPLOY_GATE must cite chrome P6");
  process.exit(1);
}

execSync("cargo test -p lertiva-shell s55_ --quiet", { stdio: "inherit" });
for (const script of [
  "verify-shell-chrome-p6-s52.mjs",
  "verify-shell-chrome-p6-s53.mjs",
  "verify-shell-chrome-p6-s54.mjs",
]) {
  execSync(`node scripts/${script}`, { stdio: "inherit" });
}

console.log("verify-shell-chrome-p6-merge: ok");

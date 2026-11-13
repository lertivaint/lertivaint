#!/usr/bin/env node
/**
 * S51 — Chrome P5 merge kapısı.
 */
import { existsSync, readFileSync } from "node:fs";
import { execSync } from "node:child_process";

const tipBranch = "cursor/shell-chrome-p5-s50-7ba5";
const mergeBranch = "cursor/shell-chrome-p5-merge-7ba5";
const gateBranch = "cursor/shell-chrome-p5-s51-7ba5";

if (!existsSync("docs/SHELL_CHROME_P5_MERGE.md")) {
  console.error("verify-shell-chrome-p5-merge: missing merge doc");
  process.exit(1);
}
const mergeDoc = readFileSync("docs/SHELL_CHROME_P5_MERGE.md", "utf8");
for (const needle of [
  "#624",
  "#617",
  tipBranch,
  mergeBranch,
  "verify-shell-chrome-p5-merge.mjs",
]) {
  if (!mergeDoc.includes(needle)) {
    console.error(`verify-shell-chrome-p5-merge: doc missing ${needle}`);
    process.exit(1);
  }
}

for (const wf of ["check.yml", "rust.yml", "web-compat.yml", "rust-matrix.yml"]) {
  const text = readFileSync(`.github/workflows/${wf}`, "utf8");
  for (const branch of [tipBranch, mergeBranch, gateBranch]) {
    if (!text.includes(branch)) {
      console.error(`verify-shell-chrome-p5-merge: ${wf} missing ${branch}`);
      process.exit(1);
    }
  }
}

const deploy = readFileSync("docs/MERGE_DEPLOY_GATE.md", "utf8");
if (!deploy.includes("shell-chrome-p5")) {
  console.error("verify-shell-chrome-p5-merge: MERGE_DEPLOY_GATE must cite chrome P5");
  process.exit(1);
}

execSync("cargo test -p lertiva-shell s51_ --quiet", { stdio: "inherit" });
for (const script of [
  "verify-shell-chrome-p5-s43.mjs",
  "verify-shell-chrome-p5-s44.mjs",
  "verify-shell-chrome-p5-s45.mjs",
  "verify-shell-chrome-p5-s46.mjs",
  "verify-shell-chrome-p5-s47.mjs",
  "verify-shell-chrome-p5-s48.mjs",
  "verify-shell-chrome-p5-s49.mjs",
  "verify-shell-chrome-p5-s50.mjs",
]) {
  execSync(`node scripts/${script}`, { stdio: "inherit" });
}

console.log("verify-shell-chrome-p5-merge: ok");

#!/usr/bin/env node
/**
 * S36 — Chrome P3 merge kapısı.
 */
import { existsSync, readFileSync } from "node:fs";
import { execSync } from "node:child_process";

const tipBranch = "cursor/shell-chrome-p3-s35-7ba5";
const mergeBranch = "cursor/shell-chrome-p3-merge-7ba5";
const gateBranch = "cursor/shell-chrome-p3-s36-7ba5";

if (!existsSync("docs/SHELL_CHROME_P3_MERGE.md")) {
  console.error("verify-shell-chrome-p3-merge: missing merge doc");
  process.exit(1);
}
const mergeDoc = readFileSync("docs/SHELL_CHROME_P3_MERGE.md", "utf8");
for (const needle of [
  "#608",
  "#601",
  tipBranch,
  mergeBranch,
  "verify-shell-chrome-p3-merge.mjs",
]) {
  if (!mergeDoc.includes(needle)) {
    console.error(`verify-shell-chrome-p3-merge: doc missing ${needle}`);
    process.exit(1);
  }
}

for (const wf of ["check.yml", "rust.yml", "web-compat.yml", "rust-matrix.yml"]) {
  const text = readFileSync(`.github/workflows/${wf}`, "utf8");
  for (const branch of [tipBranch, mergeBranch, gateBranch]) {
    if (!text.includes(branch)) {
      console.error(`verify-shell-chrome-p3-merge: ${wf} missing ${branch}`);
      process.exit(1);
    }
  }
}

const deploy = readFileSync("docs/MERGE_DEPLOY_GATE.md", "utf8");
if (!deploy.includes("shell-chrome-p3")) {
  console.error("verify-shell-chrome-p3-merge: MERGE_DEPLOY_GATE must cite chrome P3");
  process.exit(1);
}

execSync("cargo test -p lertiva-shell s36_ --quiet", { stdio: "inherit" });
for (const script of [
  "verify-shell-chrome-p3-s28.mjs",
  "verify-shell-chrome-p3-s29.mjs",
  "verify-shell-chrome-p3-s30.mjs",
  "verify-shell-chrome-p3-s31.mjs",
  "verify-shell-chrome-p3-s32.mjs",
  "verify-shell-chrome-p3-s33.mjs",
  "verify-shell-chrome-p3-s34.mjs",
  "verify-shell-chrome-p3-s35.mjs",
]) {
  execSync(`node scripts/${script}`, { stdio: "inherit" });
}

console.log("verify-shell-chrome-p3-merge: ok");

#!/usr/bin/env node
/**
 * S27 — Chrome P2 merge kapısı.
 */
import { existsSync, readFileSync } from "node:fs";
import { execSync } from "node:child_process";

const tipBranch = "cursor/shell-chrome-p2-s26-7ba5";
const mergeBranch = "cursor/shell-chrome-p2-merge-7ba5";
const gateBranch = "cursor/shell-chrome-p2-s27-7ba5";

if (!existsSync("docs/SHELL_CHROME_P2_MERGE.md")) {
  console.error("verify-shell-chrome-p2-merge: missing merge doc");
  process.exit(1);
}
const mergeDoc = readFileSync("docs/SHELL_CHROME_P2_MERGE.md", "utf8");
for (const needle of [
  "#599",
  "#593",
  tipBranch,
  mergeBranch,
  "verify-shell-chrome-p2-merge.mjs",
]) {
  if (!mergeDoc.includes(needle)) {
    console.error(`verify-shell-chrome-p2-merge: doc missing ${needle}`);
    process.exit(1);
  }
}

for (const wf of ["check.yml", "rust.yml", "web-compat.yml", "rust-matrix.yml"]) {
  const text = readFileSync(`.github/workflows/${wf}`, "utf8");
  for (const branch of [tipBranch, mergeBranch, gateBranch]) {
    if (!text.includes(branch)) {
      console.error(`verify-shell-chrome-p2-merge: ${wf} missing ${branch}`);
      process.exit(1);
    }
  }
}

const deploy = readFileSync("docs/MERGE_DEPLOY_GATE.md", "utf8");
if (!deploy.includes("shell-chrome-p2")) {
  console.error("verify-shell-chrome-p2-merge: MERGE_DEPLOY_GATE must cite chrome P2");
  process.exit(1);
}

execSync("cargo test -p lertiva-shell s27_ --quiet", { stdio: "inherit" });
for (const script of [
  "verify-shell-chrome-p2-s21.mjs",
  "verify-shell-chrome-p2-s22.mjs",
  "verify-shell-chrome-p2-s23.mjs",
  "verify-shell-chrome-p2-s24.mjs",
  "verify-shell-chrome-p2-s25.mjs",
  "verify-shell-chrome-p2-s26.mjs",
]) {
  execSync(`node scripts/${script}`, { stdio: "inherit" });
}
execSync("node scripts/verify-b2-shell-e2e.mjs", { stdio: "inherit" });

console.log("verify-shell-chrome-p2-merge: ok");

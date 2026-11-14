#!/usr/bin/env node
/**
 * S20 — Chrome P1 merge kapısı.
 */
import { existsSync, readFileSync } from "node:fs";
import { execSync } from "node:child_process";

const tipBranch = "cursor/shell-chrome-p1-s19-7ba5";
const mergeBranch = "cursor/shell-chrome-p1-merge-7ba5";

if (!existsSync("docs/SHELL_CHROME_P1_MERGE.md")) {
  console.error("verify-shell-chrome-p1-merge: missing merge doc");
  process.exit(1);
}
const mergeDoc = readFileSync("docs/SHELL_CHROME_P1_MERGE.md", "utf8");
for (const needle of ["#591", "#588", tipBranch, "verify-shell-chrome-p1-merge.mjs"]) {
  if (!mergeDoc.includes(needle)) {
    console.error(`verify-shell-chrome-p1-merge: doc missing ${needle}`);
    process.exit(1);
  }
}

for (const wf of ["check.yml", "rust.yml", "web-compat.yml", "rust-matrix.yml"]) {
  const text = readFileSync(`.github/workflows/${wf}`, "utf8");
  for (const branch of [tipBranch, mergeBranch]) {
    if (!text.includes(branch)) {
      console.error(`verify-shell-chrome-p1-merge: ${wf} missing ${branch}`);
      process.exit(1);
    }
  }
}

const deploy = readFileSync("docs/MERGE_DEPLOY_GATE.md", "utf8");
if (!deploy.includes("shell-chrome-p1")) {
  console.error("verify-shell-chrome-p1-merge: MERGE_DEPLOY_GATE must cite chrome P1");
  process.exit(1);
}

execSync("cargo test -p lertiva-shell s20_ --quiet", { stdio: "inherit" });
for (const script of [
  "verify-shell-chrome-p1-s16.mjs",
  "verify-shell-chrome-p1-s17.mjs",
  "verify-shell-chrome-p1-s18.mjs",
  "verify-shell-chrome-p1-s19.mjs",
]) {
  execSync(`node scripts/${script}`, { stdio: "inherit" });
}
execSync("node scripts/verify-b2-shell-e2e.mjs", { stdio: "inherit" });

console.log("verify-shell-chrome-p1-merge: ok");

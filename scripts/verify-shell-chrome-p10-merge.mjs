#!/usr/bin/env node
/**
 * S86 — Chrome P10 merge kapısı.
 */
import { existsSync, readFileSync } from "node:fs";
import { execSync } from "node:child_process";

const tipBranch = "cursor/shell-chrome-p10-s85-7ba5";
const mergeBranch = "cursor/shell-chrome-p10-merge-7ba5";
const gateBranch = "cursor/shell-chrome-p10-s86-7ba5";

if (!existsSync("docs/SHELL_CHROME_P10_MERGE.md")) {
  console.error("verify-shell-chrome-p10-merge: missing merge doc");
  process.exit(1);
}
const mergeDoc = readFileSync("docs/SHELL_CHROME_P10_MERGE.md", "utf8");
for (const needle of [
  "#664",
  "#661",
  tipBranch,
  mergeBranch,
  "verify-shell-chrome-p10-merge.mjs",
]) {
  if (!mergeDoc.includes(needle)) {
    console.error(`verify-shell-chrome-p10-merge: doc missing ${needle}`);
    process.exit(1);
  }
}

for (const wf of ["check.yml", "rust.yml", "web-compat.yml", "rust-matrix.yml"]) {
  const text = readFileSync(`.github/workflows/${wf}`, "utf8");
  for (const branch of [tipBranch, mergeBranch, gateBranch]) {
    if (!text.includes(branch)) {
      console.error(`verify-shell-chrome-p10-merge: ${wf} missing ${branch}`);
      process.exit(1);
    }
  }
}

const deploy = readFileSync("docs/MERGE_DEPLOY_GATE.md", "utf8");
if (!deploy.includes("shell-chrome-p10")) {
  console.error("verify-shell-chrome-p10-merge: MERGE_DEPLOY_GATE must cite chrome P10");
  process.exit(1);
}

execSync("cargo test -p lertiva-shell s86_ --quiet", { stdio: "inherit" });
for (let slice = 82; slice <= 85; slice += 1) {
  execSync(`node scripts/verify-shell-chrome-p10-s${slice}.mjs`, { stdio: "inherit" });
}

console.log("verify-shell-chrome-p10-merge: ok");

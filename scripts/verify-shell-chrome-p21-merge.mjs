#!/usr/bin/env node
/**
 * S120 — Chrome P21 merge kapısı.
 */
import { existsSync, readFileSync } from "node:fs";
import { execSync } from "node:child_process";

const tipBranch = "cursor/shell-chrome-p21-s119-7ba5";
const mergeBranch = "cursor/shell-chrome-p21-merge-7ba5";
const gateBranch = "cursor/shell-chrome-p21-s120-7ba5";

if (!existsSync("docs/SHELL_CHROME_P21_MERGE.md")) {
  console.error("verify-shell-chrome-p21-merge: missing merge doc");
  process.exit(1);
}
const mergeDoc = readFileSync("docs/SHELL_CHROME_P21_MERGE.md", "utf8");
for (const needle of [
  "#709",
  "#708",
  tipBranch,
  mergeBranch,
  "verify-shell-chrome-p21-merge.mjs",
]) {
  if (!mergeDoc.includes(needle)) {
    console.error(`verify-shell-chrome-p21-merge: doc missing ${needle}`);
    process.exit(1);
  }
}

for (const wf of ["check.yml", "rust.yml", "web-compat.yml", "rust-matrix.yml"]) {
  const text = readFileSync(`.github/workflows/${wf}`, "utf8");
  for (const branch of [tipBranch, mergeBranch, gateBranch]) {
    if (!text.includes(branch)) {
      console.error(`verify-shell-chrome-p21-merge: ${wf} missing ${branch}`);
      process.exit(1);
    }
  }
}

const deploy = readFileSync("docs/MERGE_DEPLOY_GATE.md", "utf8");
if (!deploy.includes("shell-chrome-p21")) {
  console.error("verify-shell-chrome-p21-merge: MERGE_DEPLOY_GATE must cite chrome P21");
  process.exit(1);
}

execSync("cargo test -p lertiva-shell s120_ --quiet", { stdio: "inherit" });
for (const slice of [118, 119]) {
  execSync(`node scripts/verify-shell-chrome-p21-s${slice}.mjs`, { stdio: "inherit" });
}

console.log("verify-shell-chrome-p21-merge: ok");

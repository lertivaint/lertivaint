#!/usr/bin/env node
/** S141 — Chrome P28 merge kapısı. */
import { existsSync, readFileSync } from "node:fs";
import { execSync } from "node:child_process";

const tipBranch = "cursor/shell-chrome-p28-s140-7ba5";
const mergeBranch = "cursor/shell-chrome-p28-merge-7ba5";
const gateBranch = "cursor/shell-chrome-p28-s141-7ba5";

if (!existsSync("docs/SHELL_CHROME_P28_MERGE.md")) {
  console.error("verify-shell-chrome-p28-merge: missing merge doc");
  process.exit(1);
}
const mergeDoc = readFileSync("docs/SHELL_CHROME_P28_MERGE.md", "utf8");
for (const needle of [tipBranch, mergeBranch, "verify-shell-chrome-p28-merge.mjs", "cursor/shell-chrome-p28-s139-7ba5"]) {
  if (!mergeDoc.includes(needle)) {
    console.error(`verify-shell-chrome-p28-merge: doc missing ${needle}`);
    process.exit(1);
  }
}

for (const wf of ["check.yml", "rust.yml", "web-compat.yml", "rust-matrix.yml"]) {
  const text = readFileSync(`.github/workflows/${wf}`, "utf8");
  for (const branch of [tipBranch, mergeBranch, gateBranch]) {
    if (!text.includes(branch)) {
      console.error(`verify-shell-chrome-p28-merge: ${wf} missing ${branch}`);
      process.exit(1);
    }
  }
}

const deploy = readFileSync("docs/MERGE_DEPLOY_GATE.md", "utf8");
if (!deploy.includes("shell-chrome-p28")) {
  console.error("verify-shell-chrome-p28-merge: MERGE_DEPLOY_GATE must cite chrome P28");
  process.exit(1);
}

execSync("cargo test -p lertiva-shell s141_ --quiet", { stdio: "inherit" });
for (const slice of [139, 140]) {
  execSync(`node scripts/verify-shell-chrome-p28-s${slice}.mjs`, { stdio: "inherit" });
}

console.log("verify-shell-chrome-p28-merge: ok");
#!/usr/bin/env node
/**
 * Shell product S0–S10 merge kapısı (S10 sonrası).
 */
import { existsSync, readFileSync } from "node:fs";
import { execSync } from "node:child_process";

const tipBranch = "cursor/shell-product-s10-7ba5";

if (!existsSync("docs/SHELL_PRODUCT_MERGE.md")) {
  console.error("verify-shell-product-merge: missing SHELL_PRODUCT_MERGE.md");
  process.exit(1);
}
const mergeDoc = readFileSync("docs/SHELL_PRODUCT_MERGE.md", "utf8");
for (const needle of ["#581", tipBranch, "verify-shell-product-merge.mjs", "#571"]) {
  if (!mergeDoc.includes(needle)) {
    console.error(`verify-shell-product-merge: doc missing ${needle}`);
    process.exit(1);
  }
}

for (const wf of ["check.yml", "rust.yml", "web-compat.yml", "rust-matrix.yml"]) {
  const text = readFileSync(`.github/workflows/${wf}`, "utf8");
  if (!text.includes(tipBranch)) {
    console.error(`verify-shell-product-merge: ${wf} missing PR branch ${tipBranch}`);
    process.exit(1);
  }
}

const gate = readFileSync("docs/MERGE_DEPLOY_GATE.md", "utf8");
if (!gate.includes("shell-product-s10")) {
  console.error("verify-shell-product-merge: MERGE_DEPLOY_GATE must cite shell product stack");
  process.exit(1);
}

execSync("cargo test -p lertiva-shell s11_ --quiet", { stdio: "inherit" });
execSync("node scripts/verify-b2-shell-e2e.mjs", { stdio: "inherit" });

console.log("verify-shell-product-merge: ok");

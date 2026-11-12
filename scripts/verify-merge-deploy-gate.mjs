#!/usr/bin/env node
/**
 * Merge + deploy CI contract (branch filters, deploy on main, auto-merge stack).
 */
import { existsSync, readFileSync } from "node:fs";

const doc = "docs/MERGE_DEPLOY_GATE.md";
if (!existsSync(doc)) {
  console.error("verify-merge-deploy-gate: missing MERGE_DEPLOY_GATE.md");
  process.exit(1);
}

const integrationBase = "cursor/program-e1-e13-integration-7ba5";

for (const wf of ["check.yml", "rust.yml", "web-compat.yml", "rust-matrix.yml"]) {
  const path = `.github/workflows/${wf}`;
  const text = readFileSync(path, "utf8");
  if (!text.includes(integrationBase)) {
    console.error(`verify-merge-deploy-gate: ${wf} must run on integration base PRs`);
    process.exit(1);
  }
}

const auto = readFileSync(".github/workflows/auto-merge-cursor.yml", "utf8");
if (!auto.includes("Stack defer") || !auto.includes("gh pr merge")) {
  console.error("verify-merge-deploy-gate: auto-merge must defer stack and fallback merge");
  process.exit(1);
}

const deploy = readFileSync(".github/workflows/deploy.yml", "utf8");
if (!deploy.includes("push:") || !deploy.includes("branches: [main]")) {
  console.error("verify-merge-deploy-gate: deploy must run on main push");
  process.exit(1);
}
if (!deploy.includes("verify-merge-deploy-gate.mjs")) {
  console.error("verify-merge-deploy-gate: deploy validate must run this script");
  process.exit(1);
}

const release = readFileSync(".github/workflows/release.yml", "utf8");
if (!release.includes("workflow_dispatch")) {
  console.error("verify-merge-deploy-gate: release.yml needs workflow_dispatch");
  process.exit(1);
}

console.log("verify-merge-deploy-gate: ok");

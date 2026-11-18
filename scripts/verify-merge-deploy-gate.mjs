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

const prBaseBranches = [
  "cursor/program-e1-e13-integration-7ba5",
  "cursor/product-development-wave-1-7ba5",
];

const prWorkflows = [
  "check.yml",
  "rust.yml",
  "web-compat.yml",
  "rust-matrix.yml",
  "codeql.yml",
  "dependency-audit.yml",
];

for (const wf of prWorkflows) {
  const path = `.github/workflows/${wf}`;
  if (!existsSync(path)) {
    console.error(`verify-merge-deploy-gate: missing ${path}`);
    process.exit(1);
  }
  const text = readFileSync(path, "utf8");
  for (const base of prBaseBranches) {
    if (!text.includes(base)) {
      console.error(`verify-merge-deploy-gate: ${wf} must run on PRs to ${base}`);
      process.exit(1);
    }
  }
  const branchLines = text.match(
    /pull_request:\s*\n    branches:\s*\n((?:      - .+\n)+)/,
  )?.[1];
  const count = branchLines
    ? branchLines.split("\n").filter((l) => l.trim().startsWith("-")).length
    : 0;
  if (count > 24) {
    console.error(
      `verify-merge-deploy-gate: ${wf} has ${count} PR base branches (max 24; run trim-gha-pr-base-branches.mjs)`,
    );
    process.exit(1);
  }
}

const check = readFileSync(".github/workflows/check.yml", "utf8");
if (!check.includes("verify-merge-deploy-gate.mjs")) {
  console.error("verify-merge-deploy-gate: check.yml must run this script");
  process.exit(1);
}

const auto = readFileSync(".github/workflows/auto-merge-cursor.yml", "utf8");
if (!auto.includes("Stack defer") || !auto.includes("gh pr merge")) {
  console.error("verify-merge-deploy-gate: auto-merge must defer stack and fallback merge");
  process.exit(1);
}
if (!auto.includes("Detect Actions billing block")) {
  console.error("verify-merge-deploy-gate: auto-merge must defer on billing block");
  process.exit(1);
}
if (!auto.includes("actions: read")) {
  console.error("verify-merge-deploy-gate: auto-merge needs actions: read for billing probe");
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

const productJobs = [
  { script: "scripts/verify-b3-cef-production-smoke.mjs", job: "cef production smoke (B3)" },
  { script: "scripts/verify-b5-osr-product.mjs", job: "osr e2e wired (B5)" },
  { script: "scripts/verify-b6-lertiva-roundtrip.mjs", job: "lertiva roundtrip (B6)" },
  { script: "scripts/verify-b7-distribution-product.mjs", job: "distribution product (B7)" },
  { script: "scripts/verify-b8-sdl-product.mjs", job: "sdl product (B8)" },
  { script: "scripts/verify-b9-web-compat-product.mjs", job: "web-compat product (B9)" },
  {
    script: "scripts/verify-b10-extensions-mvp.mjs",
    job: "extensions product (B10)",
  },
  {
    script: "scripts/verify-b11-devtools-smoke.mjs",
    job: "devtools product (B11)",
  },
  {
    script: "scripts/verify-b12-mobile-ship-gate.mjs",
    job: "mobile product (B12)",
  },
  {
    script: "scripts/verify-b13-sync-mvp.mjs",
    job: "sync/pwa product (B13)",
  },
];
for (const { script, job } of productJobs) {
  if (existsSync(script) && !check.includes(job)) {
    console.error(`verify-merge-deploy-gate: check.yml missing job "${job}" (${script} present)`);
    process.exit(1);
  }
}

console.log("verify-merge-deploy-gate: ok");

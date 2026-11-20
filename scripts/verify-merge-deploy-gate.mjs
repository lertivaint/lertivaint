#!/usr/bin/env node
/**
 * Merge + deploy CI contract (branch filters, deploy on main, auto-merge stack).
 */
import { existsSync, readFileSync } from "node:fs";
import { execSync } from "node:child_process";

const doc = "docs/MERGE_DEPLOY_GATE.md";
if (!existsSync(doc)) {
  console.error("verify-merge-deploy-gate: missing MERGE_DEPLOY_GATE.md");
  process.exit(1);
}

if (!existsSync("docs/GHA_STARTUP_FAILURE.md")) {
  console.error("verify-merge-deploy-gate: missing docs/GHA_STARTUP_FAILURE.md");
  process.exit(1);
}

execSync("node scripts/verify-gha-pr-base-contract.mjs", { stdio: "inherit" });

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

const pushHealth = readFileSync(".github/workflows/push-health.yml", "utf8");
if (!pushHealth.includes("push:") || !pushHealth.includes("branches: [main]")) {
  console.error("verify-merge-deploy-gate: push-health must run on main push");
  process.exit(1);
}

const deploy = readFileSync(".github/workflows/deploy.yml", "utf8");
if (!deploy.includes("workflow_run:") || !deploy.includes("push-health")) {
  console.error("verify-merge-deploy-gate: deploy must chain on push-health workflow_run");
  process.exit(1);
}
if (!deploy.includes("workflow_dispatch")) {
  console.error("verify-merge-deploy-gate: deploy needs workflow_dispatch for manual recovery");
  process.exit(1);
}
if (/\n\s+push:\s*\n/.test(deploy) && deploy.includes("branches: [main]")) {
  console.error(
    "verify-merge-deploy-gate: deploy must not push to main (use push-health + workflow_run; see GHA_STARTUP_FAILURE.md)",
  );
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

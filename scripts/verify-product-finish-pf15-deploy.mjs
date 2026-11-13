#!/usr/bin/env node
import { existsSync, readFileSync } from "node:fs";
import { execSync } from "node:child_process";
execSync("node scripts/verify-merge-deploy-gate.mjs", { stdio: "inherit" });
if (existsSync("scripts/verify-product-main-pf16.mjs")) {
  const deploy = readFileSync(".github/workflows/deploy.yml", "utf8");
  if (!deploy.includes("verify-product-main-pf16.mjs")) {
    console.error("verify-product-finish-pf15-deploy: deploy.yml PF16 step");
    process.exit(1);
  }
}
console.log("verify-product-finish-pf15-deploy: ok");

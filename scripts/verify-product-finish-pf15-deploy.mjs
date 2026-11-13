#!/usr/bin/env node
import { execSync } from "node:child_process";
execSync("node scripts/verify-merge-deploy-gate.mjs", { stdio: "inherit" });
console.log("verify-product-finish-pf15-deploy: ok");

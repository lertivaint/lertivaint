#!/usr/bin/env node
import { execSync } from "node:child_process";
execSync("node scripts/verify-b11-devtools-smoke.mjs", { stdio: "inherit" });
console.log("verify-product-finish-pf11b-devtools: ok");

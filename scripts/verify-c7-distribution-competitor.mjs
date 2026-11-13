#!/usr/bin/env node
import { execSync } from "node:child_process";

execSync("node scripts/verify-b7-distribution-product.mjs", { stdio: "inherit" });
execSync("node scripts/verify-product-finish-pf09-distribution.mjs", { stdio: "inherit" });
console.log("verify-c7-distribution-competitor: ok");

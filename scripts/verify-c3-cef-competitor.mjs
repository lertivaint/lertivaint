#!/usr/bin/env node
import { execSync } from "node:child_process";

execSync("node scripts/verify-b3-cef-production-smoke.mjs", { stdio: "inherit" });
execSync("node scripts/verify-product-finish-pf03-cef-platforms.mjs", { stdio: "inherit" });
console.log("verify-c3-cef-competitor: ok");

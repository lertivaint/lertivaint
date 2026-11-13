#!/usr/bin/env node
import { execSync } from "node:child_process";
execSync("node scripts/verify-b12-mobile-ship-gate.mjs", { stdio: "inherit" });
console.log("verify-product-finish-pf12-mobile: ok");

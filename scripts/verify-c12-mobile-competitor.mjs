#!/usr/bin/env node
import { execSync } from "node:child_process";

execSync("node scripts/verify-b12-mobile-ship-gate.mjs", { stdio: "inherit" });
execSync("node scripts/verify-product-finish-pf12-mobile.mjs", { stdio: "inherit" });
execSync("cargo test -p lertiva-mobile c12_competitor", { stdio: "inherit" });
console.log("verify-c12-mobile-competitor: ok");

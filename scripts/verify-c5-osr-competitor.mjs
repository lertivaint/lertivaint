#!/usr/bin/env node
import { execSync } from "node:child_process";

execSync("node scripts/verify-b5-osr-product.mjs", { stdio: "inherit" });
execSync("node scripts/verify-product-finish-pf04-osr-platforms.mjs", { stdio: "inherit" });
console.log("verify-c5-osr-competitor: ok");

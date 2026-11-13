#!/usr/bin/env node
import { execSync } from "node:child_process";
execSync("node scripts/verify-b2-shell-e2e.mjs", { stdio: "inherit" });
console.log("verify-product-finish-pf07-shell: ok");

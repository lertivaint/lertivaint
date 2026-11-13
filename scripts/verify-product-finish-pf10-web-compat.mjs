#!/usr/bin/env node
import { execSync } from "node:child_process";
execSync("node scripts/verify-b9-web-compat-product.mjs", { stdio: "inherit" });
console.log("verify-product-finish-pf10-web-compat: ok");

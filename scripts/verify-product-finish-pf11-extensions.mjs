#!/usr/bin/env node
import { execSync } from "node:child_process";
execSync("node scripts/verify-b10-extensions-mvp.mjs", { stdio: "inherit" });
console.log("verify-product-finish-pf11-extensions: ok");

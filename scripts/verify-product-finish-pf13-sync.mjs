#!/usr/bin/env node
import { execSync } from "node:child_process";
execSync("node scripts/verify-b13-sync-mvp.mjs", { stdio: "inherit" });
console.log("verify-product-finish-pf13-sync: ok");

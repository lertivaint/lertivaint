#!/usr/bin/env node
import { execSync } from "node:child_process";

execSync("node scripts/verify-b13-sync-mvp.mjs", { stdio: "inherit" });
execSync("node scripts/verify-product-finish-pf13-sync.mjs", { stdio: "inherit" });
execSync("cargo test -p lertiva-sync c13_", { stdio: "inherit" });
console.log("verify-c13-sync-competitor: ok");

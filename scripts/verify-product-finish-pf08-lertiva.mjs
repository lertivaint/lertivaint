#!/usr/bin/env node
import { execSync } from "node:child_process";
execSync("node scripts/verify-b6-lertiva-roundtrip.mjs", { stdio: "inherit" });
console.log("verify-product-finish-pf08-lertiva: ok");

#!/usr/bin/env node
import { execSync } from "node:child_process";
execSync("node scripts/verify-b8-sdl-product.mjs", { stdio: "inherit" });
console.log("verify-product-finish-pf14-sdl: ok");

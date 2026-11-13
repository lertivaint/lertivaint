#!/usr/bin/env node
import { execSync } from "node:child_process";

execSync("node scripts/verify-b8-sdl-product.mjs", { stdio: "inherit" });
execSync("node scripts/verify-product-finish-pf14-sdl.mjs", { stdio: "inherit" });
console.log("verify-c8-sdl-competitor: ok");

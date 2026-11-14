#!/usr/bin/env node
import { execSync } from "node:child_process";
execSync("node scripts/verify-shell-chrome-p30-merge.mjs", { stdio: "inherit" });
console.log("verify-shell-chrome-p30-s147: ok");
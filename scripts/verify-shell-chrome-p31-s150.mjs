#!/usr/bin/env node
import { execSync } from "node:child_process";
execSync("node scripts/verify-shell-chrome-p31-merge.mjs", { stdio: "inherit" });
console.log("verify-shell-chrome-p31-s150: ok");
#!/usr/bin/env node
import { readFileSync } from "node:fs";

if (!readFileSync("e2e/shell-keyboard-tour.spec.mjs", "utf8").includes("P33 S155")) process.exit(1);
console.log("verify-shell-chrome-p33-s155: ok");
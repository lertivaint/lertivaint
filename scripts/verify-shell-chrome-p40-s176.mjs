#!/usr/bin/env node
import { readFileSync } from "node:fs";

if (!readFileSync("e2e/shell-keyboard-tour.spec.mjs", "utf8").includes("P40 S176")) process.exit(1);
if (!readFileSync("e2e/shell-keyboard-tour.spec.mjs", "utf8").includes("__chromeShellWaves")) process.exit(1);
console.log("verify-shell-chrome-p40-s176: ok");
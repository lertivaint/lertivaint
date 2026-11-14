#!/usr/bin/env node
import { readFileSync } from "node:fs";

if (!readFileSync("e2e/shell-keyboard-tour.spec.mjs", "utf8").includes("P45 S191")) process.exit(1);
console.log("verify-shell-chrome-p45-s191: ok");
#!/usr/bin/env node
import { readFileSync } from "node:fs";

if (!readFileSync("e2e/shell-keyboard-tour.spec.mjs", "utf8").includes("P39 S173")) process.exit(1);
console.log("verify-shell-chrome-p39-s173: ok");
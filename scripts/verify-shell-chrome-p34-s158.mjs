#!/usr/bin/env node
import { readFileSync } from "node:fs";

if (!readFileSync("e2e/shell-keyboard-tour.spec.mjs", "utf8").includes("P34 S158")) process.exit(1);
console.log("verify-shell-chrome-p34-s158: ok");
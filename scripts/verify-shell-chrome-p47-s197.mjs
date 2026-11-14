#!/usr/bin/env node
import { readFileSync } from "node:fs";

if (!readFileSync("e2e/shell-keyboard-tour.spec.mjs", "utf8").includes("P47 S197")) process.exit(1);
console.log("verify-shell-chrome-p47-s197: ok");
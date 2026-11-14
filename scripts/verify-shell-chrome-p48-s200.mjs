#!/usr/bin/env node
import { readFileSync } from "node:fs";

if (!readFileSync("e2e/shell-keyboard-tour.spec.mjs", "utf8").includes("P48 S200")) process.exit(1);
console.log("verify-shell-chrome-p48-s200: ok");
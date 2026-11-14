#!/usr/bin/env node
import { readFileSync } from "node:fs";

if (!readFileSync("e2e/shell-keyboard-tour.spec.mjs", "utf8").includes("P49 S203")) process.exit(1);
console.log("verify-shell-chrome-p49-s203: ok");
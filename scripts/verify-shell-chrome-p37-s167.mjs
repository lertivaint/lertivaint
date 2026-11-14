#!/usr/bin/env node
import { readFileSync } from "node:fs";

if (!readFileSync("e2e/shell-keyboard-tour.spec.mjs", "utf8").includes("P37 S167")) process.exit(1);
console.log("verify-shell-chrome-p37-s167: ok");
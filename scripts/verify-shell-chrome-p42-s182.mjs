#!/usr/bin/env node
import { readFileSync } from "node:fs";

if (!readFileSync("e2e/shell-keyboard-tour.spec.mjs", "utf8").includes("P42 S182")) process.exit(1);
console.log("verify-shell-chrome-p42-s182: ok");
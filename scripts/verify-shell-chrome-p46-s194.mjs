#!/usr/bin/env node
import { readFileSync } from "node:fs";

if (!readFileSync("e2e/shell-keyboard-tour.spec.mjs", "utf8").includes("P46 S194")) process.exit(1);
console.log("verify-shell-chrome-p46-s194: ok");
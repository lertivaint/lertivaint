#!/usr/bin/env node
import { readFileSync } from "node:fs";

if (!readFileSync("e2e/shell-keyboard-tour.spec.mjs", "utf8").includes("P35 S161")) process.exit(1);
console.log("verify-shell-chrome-p35-s161: ok");
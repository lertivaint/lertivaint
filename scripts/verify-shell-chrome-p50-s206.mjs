#!/usr/bin/env node
import { readFileSync } from "node:fs";

if (!readFileSync("e2e/shell-keyboard-tour.spec.mjs", "utf8").includes("P50 S206")) process.exit(1);
console.log("verify-shell-chrome-p50-s206: ok");
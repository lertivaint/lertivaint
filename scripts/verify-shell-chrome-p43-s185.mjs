#!/usr/bin/env node
import { readFileSync } from "node:fs";

if (!readFileSync("e2e/shell-keyboard-tour.spec.mjs", "utf8").includes("P43 S185")) process.exit(1);
console.log("verify-shell-chrome-p43-s185: ok");
#!/usr/bin/env node
import { readFileSync } from "node:fs";

const spec = readFileSync("e2e/shell-keyboard-tour.spec.mjs", "utf8");
if (!spec.includes("P38 S170")) process.exit(1);
if (!spec.includes("data-chrome-side-panel-inert-wave")) process.exit(1);
console.log("verify-shell-chrome-p38-s170: ok");
#!/usr/bin/env node
import { readFileSync } from "node:fs";
import { execSync } from "node:child_process";

if (!readFileSync("e2e/shell-keyboard-tour.spec.mjs", "utf8").includes("P32 S152")) process.exit(1);
execSync("cargo test -p lertiva-shell s152_ --quiet", { stdio: "inherit" });
console.log("verify-shell-chrome-p32-s152: ok");
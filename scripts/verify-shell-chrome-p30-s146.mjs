#!/usr/bin/env node
import { readFileSync } from "node:fs";
import { execSync } from "node:child_process";

if (!readFileSync("docs/SHELL_CHROME_P30.md", "utf8").includes("**S146**")) process.exit(1);
if (!readFileSync("e2e/shell-keyboard-tour.spec.mjs", "utf8").includes("P30 S146")) process.exit(1);
execSync("cargo test -p lertiva-shell s146_ --quiet", { stdio: "inherit" });
console.log("verify-shell-chrome-p30-s146: ok");
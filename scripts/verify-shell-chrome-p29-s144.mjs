#!/usr/bin/env node
import { readFileSync } from "node:fs";
import { execSync } from "node:child_process";

if (!readFileSync("docs/SHELL_CHROME_P29.md", "utf8").includes("**S144**")) process.exit(1);
execSync("node scripts/verify-shell-chrome-p29-merge.mjs", { stdio: "inherit" });
execSync("cargo test -p lertiva-shell s144_ --quiet", { stdio: "inherit" });
console.log("verify-shell-chrome-p29-s144: ok");
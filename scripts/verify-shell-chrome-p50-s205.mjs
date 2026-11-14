#!/usr/bin/env node
import { readFileSync } from "node:fs";
import { execSync } from "node:child_process";

const doc = readFileSync("docs/SHELL_CHROME_P50.md", "utf8");
if (!doc.includes("**S205**") || !doc.includes("persist v39")) process.exit(1);
execSync("cargo test -p lertiva-shell s205_ --quiet", { stdio: "inherit" });
console.log("verify-shell-chrome-p50-s205: ok");
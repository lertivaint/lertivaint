#!/usr/bin/env node
import { readFileSync } from "node:fs";
import { execSync } from "node:child_process";

const doc = readFileSync("docs/SHELL_CHROME_P43.md", "utf8");
if (!doc.includes("**S184**") || !doc.includes("persist v39")) process.exit(1);
const chrome = readFileSync("apps/explorer-desktop/ui/shell-chrome.js", "utf8");
if (!chrome.includes("CHROME_SHELL_WAVES_MANIFEST_ID")) process.exit(1);
if (!chrome.includes("manifestId")) process.exit(1);
execSync("cargo test -p lertiva-shell s184_ --quiet", { stdio: "inherit" });
console.log("verify-shell-chrome-p43-s184: ok");
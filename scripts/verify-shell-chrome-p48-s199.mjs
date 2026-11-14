#!/usr/bin/env node
import { readFileSync } from "node:fs";
import { execSync } from "node:child_process";

const doc = readFileSync("docs/SHELL_CHROME_P48.md", "utf8");
if (!doc.includes("**S199**") || !doc.includes("persist v39")) process.exit(1);
const chrome = readFileSync("apps/explorer-desktop/ui/shell-chrome.js", "utf8");
if (!chrome.includes("chromeShellWavesProgramWave")) process.exit(1);
execSync("cargo test -p lertiva-shell s199_ --quiet", { stdio: "inherit" });
console.log("verify-shell-chrome-p48-s199: ok");
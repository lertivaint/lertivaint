#!/usr/bin/env node
import { readFileSync } from "node:fs";
import { execSync } from "node:child_process";

const doc = readFileSync("docs/SHELL_CHROME_P45.md", "utf8");
if (!doc.includes("**S190**") || !doc.includes("persist v39")) process.exit(1);
const chrome = readFileSync("apps/explorer-desktop/ui/shell-chrome.js", "utf8");
if (!chrome.includes("chromeShellWavesSnapshotWave")) process.exit(1);
execSync("cargo test -p lertiva-shell s190_ --quiet", { stdio: "inherit" });
console.log("verify-shell-chrome-p45-s190: ok");
#!/usr/bin/env node
import { readFileSync } from "node:fs";
import { execSync } from "node:child_process";

const doc = readFileSync("docs/SHELL_CHROME_P42.md", "utf8");
if (!doc.includes("**S181**") || !doc.includes("persist v39")) process.exit(1);
const chrome = readFileSync("apps/explorer-desktop/ui/shell-chrome.js", "utf8");
if (!chrome.includes("chromeSidePanelWaveMarkersSync")) process.exit(1);
execSync("cargo test -p lertiva-shell s181_ --quiet", { stdio: "inherit" });
console.log("verify-shell-chrome-p42-s181: ok");
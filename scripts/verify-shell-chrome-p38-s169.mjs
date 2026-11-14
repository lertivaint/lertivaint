#!/usr/bin/env node
import { readFileSync } from "node:fs";
import { execSync } from "node:child_process";

const doc = readFileSync("docs/SHELL_CHROME_P38.md", "utf8");
if (!doc.includes("**S169**") || !doc.includes("persist v39")) process.exit(1);
const chrome = readFileSync("apps/explorer-desktop/ui/shell-chrome.js", "utf8");
if (!chrome.includes("syncChromeSidePanelWaveMarkers")) process.exit(1);
if (chrome.includes("wave_markers_stub")) process.exit(1);
execSync("cargo test -p lertiva-shell s169_ --quiet", { stdio: "inherit" });
console.log("verify-shell-chrome-p38-s169: ok");
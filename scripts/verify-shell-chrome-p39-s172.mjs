#!/usr/bin/env node
import { readFileSync } from "node:fs";
import { execSync } from "node:child_process";

const doc = readFileSync("docs/SHELL_CHROME_P39.md", "utf8");
if (!doc.includes("**S172**") || !doc.includes("persist v39")) process.exit(1);
const chrome = readFileSync("apps/explorer-desktop/ui/shell-chrome.js", "utf8");
if (!chrome.includes("CHROME_SIDE_PANEL_WAVE_MARKERS_SYNC")) process.exit(1);
if (!chrome.includes("sync_side_panel_wave_markers")) process.exit(1);
execSync("cargo test -p lertiva-shell s172_ --quiet", { stdio: "inherit" });
console.log("verify-shell-chrome-p39-s172: ok");
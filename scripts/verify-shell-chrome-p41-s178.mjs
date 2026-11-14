#!/usr/bin/env node
import { readFileSync } from "node:fs";
import { execSync } from "node:child_process";

const doc = readFileSync("docs/SHELL_CHROME_P41.md", "utf8");
if (!doc.includes("**S178**") || !doc.includes("persist v39")) process.exit(1);
const chrome = readFileSync("apps/explorer-desktop/ui/shell-chrome.js", "utf8");
if (!chrome.includes("CHROME_SHELL_WAVES_TOUR_WAVE_ID")) process.exit(1);
if (!chrome.includes("chromeShellWavesTourWave")) process.exit(1);
execSync("cargo test -p lertiva-shell s178_ --quiet", { stdio: "inherit" });
console.log("verify-shell-chrome-p41-s178: ok");
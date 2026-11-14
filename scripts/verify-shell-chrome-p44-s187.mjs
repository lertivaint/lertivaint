#!/usr/bin/env node
import { readFileSync } from "node:fs";
import { execSync } from "node:child_process";

const doc = readFileSync("docs/SHELL_CHROME_P44.md", "utf8");
if (!doc.includes("**S187**") || !doc.includes("persist v39")) process.exit(1);
const chrome = readFileSync("apps/explorer-desktop/ui/shell-chrome.js", "utf8");
if (!chrome.includes("publishChromeShellWavesSnapshotForTour")) process.exit(1);
execSync("cargo test -p lertiva-shell s187_ --quiet", { stdio: "inherit" });
console.log("verify-shell-chrome-p44-s187: ok");
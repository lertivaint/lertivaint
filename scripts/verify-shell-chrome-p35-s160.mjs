#!/usr/bin/env node
import { readFileSync } from "node:fs";
import { execSync } from "node:child_process";

const doc = readFileSync("docs/SHELL_CHROME_P35.md", "utf8");
if (!doc.includes("**S160**") || !doc.includes("persist v39")) process.exit(1);
const chrome = readFileSync("apps/explorer-desktop/ui/shell-chrome.js", "utf8");
if (!chrome.includes("syncChromeSidePanelToggleKeyShortcuts")) process.exit(1);
if (chrome.includes("keyshortcuts_stub")) process.exit(1);
execSync("cargo test -p lertiva-shell s160_ --quiet", { stdio: "inherit" });
console.log("verify-shell-chrome-p35-s160: ok");
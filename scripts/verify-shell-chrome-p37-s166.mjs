#!/usr/bin/env node
import { readFileSync } from "node:fs";
import { execSync } from "node:child_process";

const doc = readFileSync("docs/SHELL_CHROME_P37.md", "utf8");
if (!doc.includes("**S166**") || !doc.includes("persist v39")) process.exit(1);
const chrome = readFileSync("apps/explorer-desktop/ui/shell-chrome.js", "utf8");
if (!chrome.includes("syncChromeSidePanelCloseKeyShortcuts")) process.exit(1);
if (chrome.includes("close_keyshortcuts_stub")) process.exit(1);
execSync("cargo test -p lertiva-shell s166_ --quiet", { stdio: "inherit" });
console.log("verify-shell-chrome-p37-s166: ok");
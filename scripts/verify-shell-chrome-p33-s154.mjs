#!/usr/bin/env node
import { readFileSync } from "node:fs";
import { execSync } from "node:child_process";

const doc = readFileSync("docs/SHELL_CHROME_P33.md", "utf8");
if (!doc.includes("**S154**") || !doc.includes("persist v39")) process.exit(1);
const html = readFileSync("apps/explorer-desktop/ui/index.html", "utf8");
if (!html.includes('id="chrome-side-panel-announcer"')) process.exit(1);
const chrome = readFileSync("apps/explorer-desktop/ui/shell-chrome.js", "utf8");
if (!chrome.includes("syncChromeSidePanelAnnouncer")) process.exit(1);
execSync("cargo test -p lertiva-shell s154_ --quiet", { stdio: "inherit" });
console.log("verify-shell-chrome-p33-s154: ok");
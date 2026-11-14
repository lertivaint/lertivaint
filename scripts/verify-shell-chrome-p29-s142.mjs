#!/usr/bin/env node
import { readFileSync } from "node:fs";
import { execSync } from "node:child_process";

const doc = readFileSync("docs/SHELL_CHROME_P29.md", "utf8");
if (!doc.includes("**S142**") || !doc.includes("persist v39")) process.exit(1);
const lib = readFileSync("crates/lertiva-shell/src/lib.rs", "utf8");
if (lib.includes("inert_chrome_panels_stub")) process.exit(1);
const chrome = readFileSync("apps/explorer-desktop/ui/shell-chrome.js", "utf8");
if (!chrome.includes("#chrome-panels")) process.exit(1);
const spec = readFileSync("e2e/shell-keyboard-tour.spec.mjs", "utf8");
if (!spec.includes("P29 S142")) process.exit(1);
execSync("cargo test -p lertiva-shell s142_ --quiet", { stdio: "inherit" });
console.log("verify-shell-chrome-p29-s142: ok");
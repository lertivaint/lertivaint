#!/usr/bin/env node
/**
 * Chrome P3 S28 — Ctrl+J indirme rafı odağı.
 */
import { readFileSync } from "node:fs";
import { execSync } from "node:child_process";

const doc = readFileSync("docs/SHELL_CHROME_P3.md", "utf8");
if (!doc.includes("**S28**") || !doc.includes("persist v19")) {
  console.error("verify-shell-chrome-p3-s28: doc incomplete");
  process.exit(1);
}

const lib = readFileSync("crates/lertiva-shell/src/lib.rs", "utf8");
const versionMatch = lib.match(/PERSIST_VERSION:\s*u32\s*=\s*(\d+)/);
const persistVersion = versionMatch ? Number(versionMatch[1]) : 0;
if (persistVersion < 19) {
  console.error("verify-shell-chrome-p3-s28: expected persist >= v19");
  process.exit(1);
}
if (lib.includes("downloads_shelf_stub")) {
  console.error("verify-shell-chrome-p3-s28: downloads_shelf_stub forbidden");
  process.exit(1);
}

const settings = readFileSync("crates/lertiva-shell/src/shell_settings.rs", "utf8");
if (!settings.includes("downloads_shelf_keyboard_shortcut")) {
  console.error("verify-shell-chrome-p3-s28: missing downloads_shelf_keyboard_shortcut");
  process.exit(1);
}

const main = readFileSync("apps/explorer-desktop/ui/main.js", "utf8");
if (!main.includes("focusDownloadShelf") || !main.includes('shift && ev.key.toLowerCase() === "j"')) {
  console.error("verify-shell-chrome-p3-s28: Ctrl+J / Ctrl+Shift+J wiring missing");
  process.exit(1);
}

const ui = readFileSync("apps/explorer-desktop/ui/index.html", "utf8");
if (!ui.includes("settings-downloads-shelf-shortcut")) {
  console.error("verify-shell-chrome-p3-s28: settings UI missing");
  process.exit(1);
}

execSync("cargo test -p lertiva-shell s28_ --quiet", { stdio: "inherit" });

console.log("verify-shell-chrome-p3-s28: ok");

#!/usr/bin/env node
/** P36 / S164 — side-panel a11y wave manifest vs source + wave id. */
import { readFileSync } from "node:fs";
import { execSync } from "node:child_process";

const WAVE = "side-panel-a11y-p32-p35";
const SYMBOLS = [
  "CHROME_A11Y_THEME_SIDE_PANEL",
  "CHROME_SIDE_PANEL_ANNOUNCER_ID",
  "CHROME_SIDE_PANEL_TOGGLE_HASPOPUP",
  "CHROME_SIDE_PANEL_TOGGLE_KEYSHORTCUTS",
  "syncChromeSidePanelA11yTheme",
  "syncChromeSidePanelAnnouncer",
  "syncChromeSidePanelToggleHasPopup",
  "syncChromeSidePanelToggleKeyShortcuts",
];

const chrome = readFileSync("apps/explorer-desktop/ui/shell-chrome.js", "utf8");
if (!chrome.includes(`CHROME_SIDE_PANEL_A11Y_WAVE_ID = "${WAVE}"`)) {
  console.error("verify-shell-chrome-p36-a11y-wave: wave id mismatch");
  process.exit(1);
}
for (const sym of SYMBOLS) {
  if (!chrome.includes(sym)) {
    console.error(`verify-shell-chrome-p36-a11y-wave: missing ${sym}`);
    process.exit(1);
  }
}
const html = readFileSync("apps/explorer-desktop/ui/index.html", "utf8");
if (!html.includes('id="chrome-side-panel-announcer"')) process.exit(1);
const doc = readFileSync("docs/SHELL_CHROME_P36.md", "utf8");
if (!doc.includes(WAVE) || !doc.includes("**S163**")) {
  console.error("verify-shell-chrome-p36-a11y-wave: doc incomplete");
  process.exit(1);
}
const spec = readFileSync("e2e/shell-keyboard-tour.spec.mjs", "utf8");
if (!spec.includes("P36 S164")) process.exit(1);
if (readFileSync("crates/lertiva-shell/src/lib.rs", "utf8").includes("a11y_wave_stub")) {
  process.exit(1);
}
execSync("cargo test -p lertiva-shell s163_ --quiet", { stdio: "inherit" });
execSync("cargo test -p lertiva-shell s164_ --quiet", { stdio: "inherit" });
console.log("verify-shell-chrome-p36-a11y-wave: ok");
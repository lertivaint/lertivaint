#!/usr/bin/env node
/**
 * Chrome P10 S84 — yan panel kapat düğmeleri.
 */
import { readFileSync } from "node:fs";
import { execSync } from "node:child_process";

const doc = readFileSync("docs/SHELL_CHROME_P10.md", "utf8");
if (!doc.includes("**S84**") || !doc.includes("persist v39")) {
  console.error("verify-shell-chrome-p10-s84: doc incomplete");
  process.exit(1);
}

const lib = readFileSync("crates/lertiva-shell/src/lib.rs", "utf8");
if (lib.includes("side_panel_close_stub")) {
  console.error("verify-shell-chrome-p10-s84: side_panel_close_stub forbidden");
  process.exit(1);
}

const html = readFileSync("apps/explorer-desktop/ui/index.html", "utf8");
for (const id of [
  "history-panel-close",
  "site-permissions-panel-close",
  "shell-settings-panel-close",
]) {
  if (!html.includes(`id="${id}"`)) {
    console.error(`verify-shell-chrome-p10-s84: missing ${id}`);
    process.exit(1);
  }
}

const chrome = readFileSync("apps/explorer-desktop/ui/shell-chrome.js", "utf8");
if (!chrome.includes("getElementById(`${panelId}-close`)") || !chrome.includes("toggleSidePanel(panelId, false)")) {
  console.error("verify-shell-chrome-p10-s84: close wiring missing");
  process.exit(1);
}

for (const ftl of ["en.ftl", "tr.ftl"]) {
  const text = readFileSync(`apps/explorer-desktop/ui/locales/${ftl}`, "utf8");
  if (!text.includes("shell-side-panel-close-label")) {
    console.error(`verify-shell-chrome-p10-s84: missing i18n in ${ftl}`);
    process.exit(1);
  }
}

const spec = readFileSync("e2e/shell-keyboard-tour.spec.mjs", "utf8");
if (!spec.includes("P10 S84") || !spec.includes("shell-settings-panel-close")) {
  console.error("verify-shell-chrome-p10-s84: tour spec incomplete");
  process.exit(1);
}

execSync("cargo test -p lertiva-shell s84_ --quiet", { stdio: "inherit" });

console.log("verify-shell-chrome-p10-s84: ok");

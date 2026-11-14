#!/usr/bin/env node
/**
 * Chrome P9 S80 — kaydet durum metni.
 */
import { readFileSync } from "node:fs";
import { execSync } from "node:child_process";

const doc = readFileSync("docs/SHELL_CHROME_P9.md", "utf8");
if (!doc.includes("**S80**") || !doc.includes("persist v39")) {
  console.error("verify-shell-chrome-p9-s80: doc incomplete");
  process.exit(1);
}

const lib = readFileSync("crates/lertiva-shell/src/lib.rs", "utf8");
if (lib.includes("settings_save_status_stub")) {
  console.error("verify-shell-chrome-p9-s80: settings_save_status_stub forbidden");
  process.exit(1);
}

const html = readFileSync("apps/explorer-desktop/ui/index.html", "utf8");
if (!html.includes('id="shell-settings-save-status"') || !html.includes('role="status"')) {
  console.error("verify-shell-chrome-p9-s80: missing save status element");
  process.exit(1);
}
const actionsStart = html.indexOf("shell-settings-actions-group");
const statusPos = html.indexOf("shell-settings-save-status");
if (statusPos < actionsStart) {
  console.error("verify-shell-chrome-p9-s80: status must be in actions group");
  process.exit(1);
}

const mainJs = readFileSync("apps/explorer-desktop/ui/main.js", "utf8");
if (!mainJs.includes("shell-settings-save-status") || !mainJs.includes("shell-settings-saved-status")) {
  console.error("verify-shell-chrome-p9-s80: main.js save status handler missing");
  process.exit(1);
}

const shellChrome = readFileSync("apps/explorer-desktop/ui/shell-chrome.js", "utf8");
if (!shellChrome.includes("shell-settings-save-status")) {
  console.error("verify-shell-chrome-p9-s80: refresh must clear status");
  process.exit(1);
}

for (const ftl of ["en.ftl", "tr.ftl"]) {
  const text = readFileSync(`apps/explorer-desktop/ui/locales/${ftl}`, "utf8");
  if (!text.includes("shell-settings-saved-status")) {
    console.error(`verify-shell-chrome-p9-s80: missing i18n in ${ftl}`);
    process.exit(1);
  }
}

const spec = readFileSync("e2e/shell-keyboard-tour.spec.mjs", "utf8");
if (!spec.includes("P9 S80") || !spec.includes("shell-settings-save-status")) {
  console.error("verify-shell-chrome-p9-s80: tour spec incomplete");
  process.exit(1);
}

execSync("cargo test -p lertiva-shell s80_ --quiet", { stdio: "inherit" });

console.log("verify-shell-chrome-p9-s80: ok");

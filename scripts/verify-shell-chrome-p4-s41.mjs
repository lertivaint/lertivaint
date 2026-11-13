#!/usr/bin/env node
/**
 * Chrome P4 S41 — başarısız indirme satırında Enter/Space ile yeniden dene.
 */
import { readFileSync } from "node:fs";
import { execSync } from "node:child_process";

const doc = readFileSync("docs/SHELL_CHROME_P4.md", "utf8");
if (!doc.includes("**S41**") || !doc.includes("persist v31")) {
  console.error("verify-shell-chrome-p4-s41: doc incomplete");
  process.exit(1);
}

const lib = readFileSync("crates/lertiva-shell/src/lib.rs", "utf8");
const versionMatch = lib.match(/PERSIST_VERSION:\s*u32\s*=\s*(\d+)/);
const persistVersion = versionMatch ? Number(versionMatch[1]) : 0;
if (persistVersion < 31) {
  console.error("verify-shell-chrome-p4-s41: expected persist >= v31");
  process.exit(1);
}
if (lib.includes("download_failed_enter_retries_stub")) {
  console.error("verify-shell-chrome-p4-s41: download_failed_enter_retries_stub forbidden");
  process.exit(1);
}

const settings = readFileSync("crates/lertiva-shell/src/shell_settings.rs", "utf8");
if (!settings.includes("download_failed_enter_retries")) {
  console.error("verify-shell-chrome-p4-s41: missing download_failed_enter_retries");
  process.exit(1);
}

const chrome = readFileSync("apps/explorer-desktop/ui/shell-chrome.js", "utf8");
if (
  !chrome.includes("download-filename-retryable") ||
  !chrome.includes("chromeDownloadFailedEnterRetryEnabled")
) {
  console.error("verify-shell-chrome-p4-s41: failed row keyboard UI missing");
  process.exit(1);
}

const ui = readFileSync("apps/explorer-desktop/ui/index.html", "utf8");
if (!ui.includes("settings-download-failed-enter-retries")) {
  console.error("verify-shell-chrome-p4-s41: settings UI missing");
  process.exit(1);
}

execSync("cargo test -p lertiva-shell s41_ --quiet", { stdio: "inherit" });

console.log("verify-shell-chrome-p4-s41: ok");

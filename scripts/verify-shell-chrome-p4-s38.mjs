#!/usr/bin/env node
/**
 * Chrome P4 S38 — başarısız indirmeyi yeniden dene.
 */
import { readFileSync } from "node:fs";
import { execSync } from "node:child_process";

const doc = readFileSync("docs/SHELL_CHROME_P4.md", "utf8");
if (!doc.includes("**S38**") || !doc.includes("persist v28")) {
  console.error("verify-shell-chrome-p4-s38: doc incomplete");
  process.exit(1);
}

const lib = readFileSync("crates/lertiva-shell/src/lib.rs", "utf8");
const versionMatch = lib.match(/PERSIST_VERSION:\s*u32\s*=\s*(\d+)/);
const persistVersion = versionMatch ? Number(versionMatch[1]) : 0;
if (persistVersion < 28) {
  console.error("verify-shell-chrome-p4-s38: expected persist >= v28");
  process.exit(1);
}
if (lib.includes("retry_download_stub")) {
  console.error("verify-shell-chrome-p4-s38: retry_download_stub forbidden");
  process.exit(1);
}
if (!lib.includes("retry_failed_download") || !lib.includes("DownloadNotRetryable")) {
  console.error("verify-shell-chrome-p4-s38: retry_failed_download missing");
  process.exit(1);
}

const tauri = readFileSync("apps/explorer-desktop/src-tauri/src/lib.rs", "utf8");
if (!tauri.includes("shell_retry_download") || !tauri.includes("execute_download_fetch")) {
  console.error("verify-shell-chrome-p4-s38: tauri retry download missing");
  process.exit(1);
}

const chrome = readFileSync("apps/explorer-desktop/ui/shell-chrome.js", "utf8");
if (!chrome.includes("__lertivaShellRetryDownload") || !chrome.includes("download-retry")) {
  console.error("verify-shell-chrome-p4-s38: shelf retry UI missing");
  process.exit(1);
}

execSync("cargo test -p lertiva-shell s38_ --quiet", { stdio: "inherit" });

console.log("verify-shell-chrome-p4-s38: ok");

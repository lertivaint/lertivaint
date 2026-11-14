#!/usr/bin/env node
/**
 * Chrome P3 S29 — tamamlanmış indirmeyi aç.
 */
import { readFileSync } from "node:fs";
import { execSync } from "node:child_process";

const doc = readFileSync("docs/SHELL_CHROME_P3.md", "utf8");
if (!doc.includes("**S29**") || !doc.includes("persist v20")) {
  console.error("verify-shell-chrome-p3-s29: doc incomplete");
  process.exit(1);
}

const lib = readFileSync("crates/lertiva-shell/src/lib.rs", "utf8");
const versionMatch = lib.match(/PERSIST_VERSION:\s*u32\s*=\s*(\d+)/);
const persistVersion = versionMatch ? Number(versionMatch[1]) : 0;
if (persistVersion < 20) {
  console.error("verify-shell-chrome-p3-s29: expected persist >= v20");
  process.exit(1);
}
if (lib.includes("open_download_stub")) {
  console.error("verify-shell-chrome-p3-s29: open_download_stub forbidden");
  process.exit(1);
}
if (!lib.includes("openable_download_path") || !lib.includes("DownloadNotOpenable")) {
  console.error("verify-shell-chrome-p3-s29: openable download path missing");
  process.exit(1);
}

const tauri = readFileSync("apps/explorer-desktop/src-tauri/src/lib.rs", "utf8");
if (!tauri.includes("shell_open_download") || !tauri.includes("open_path_in_os_shell")) {
  console.error("verify-shell-chrome-p3-s29: tauri open download missing");
  process.exit(1);
}

const chrome = readFileSync("apps/explorer-desktop/ui/shell-chrome.js", "utf8");
if (!chrome.includes("__lertivaShellOpenDownload") || !chrome.includes("download-filename-openable")) {
  console.error("verify-shell-chrome-p3-s29: shelf open UI missing");
  process.exit(1);
}

execSync("cargo test -p lertiva-shell s29_ --quiet", { stdio: "inherit" });

console.log("verify-shell-chrome-p3-s29: ok");

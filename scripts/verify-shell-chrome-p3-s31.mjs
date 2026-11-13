#!/usr/bin/env node
/**
 * Chrome P3 S31 — tamamlanmış indirme yolunu panoya kopyala.
 */
import { readFileSync } from "node:fs";
import { execSync } from "node:child_process";

const doc = readFileSync("docs/SHELL_CHROME_P3.md", "utf8");
if (!doc.includes("**S31**") || !doc.includes("persist v22")) {
  console.error("verify-shell-chrome-p3-s31: doc incomplete");
  process.exit(1);
}

const lib = readFileSync("crates/lertiva-shell/src/lib.rs", "utf8");
const versionMatch = lib.match(/PERSIST_VERSION:\s*u32\s*=\s*(\d+)/);
const persistVersion = versionMatch ? Number(versionMatch[1]) : 0;
if (persistVersion < 22) {
  console.error("verify-shell-chrome-p3-s31: expected persist >= v22");
  process.exit(1);
}
if (lib.includes("copy_download_path_stub")) {
  console.error("verify-shell-chrome-p3-s31: copy_download_path_stub forbidden");
  process.exit(1);
}
if (!lib.includes("copyable_download_path")) {
  console.error("verify-shell-chrome-p3-s31: copyable_download_path missing");
  process.exit(1);
}

const tauri = readFileSync("apps/explorer-desktop/src-tauri/src/lib.rs", "utf8");
if (!tauri.includes("shell_copyable_download_path")) {
  console.error("verify-shell-chrome-p3-s31: tauri copyable download path missing");
  process.exit(1);
}

const chrome = readFileSync("apps/explorer-desktop/ui/shell-chrome.js", "utf8");
if (
  !chrome.includes("__lertivaShellCopyDownloadPath") ||
  !chrome.includes("download-copy-path")
) {
  console.error("verify-shell-chrome-p3-s31: shelf copy-path UI missing");
  process.exit(1);
}

const main = readFileSync("apps/explorer-desktop/ui/main.js", "utf8");
if (!main.includes("navigator.clipboard") || !main.includes("shell_copyable_download_path")) {
  console.error("verify-shell-chrome-p3-s31: clipboard wiring missing");
  process.exit(1);
}

execSync("cargo test -p lertiva-shell s31_ --quiet", { stdio: "inherit" });

console.log("verify-shell-chrome-p3-s31: ok");

#!/usr/bin/env node
/**
 * Chrome P3 S30 — tamamlanmış indirmeyi klasörde göster.
 */
import { readFileSync } from "node:fs";
import { execSync } from "node:child_process";

const doc = readFileSync("docs/SHELL_CHROME_P3.md", "utf8");
if (!doc.includes("**S30**") || !doc.includes("persist v21")) {
  console.error("verify-shell-chrome-p3-s30: doc incomplete");
  process.exit(1);
}

const lib = readFileSync("crates/lertiva-shell/src/lib.rs", "utf8");
const versionMatch = lib.match(/PERSIST_VERSION:\s*u32\s*=\s*(\d+)/);
const persistVersion = versionMatch ? Number(versionMatch[1]) : 0;
if (persistVersion < 21) {
  console.error("verify-shell-chrome-p3-s30: expected persist >= v21");
  process.exit(1);
}
if (lib.includes("show_in_folder_stub")) {
  console.error("verify-shell-chrome-p3-s30: show_in_folder_stub forbidden");
  process.exit(1);
}
if (!lib.includes("show_in_folder_download_path")) {
  console.error("verify-shell-chrome-p3-s30: show_in_folder_download_path missing");
  process.exit(1);
}

const tauri = readFileSync("apps/explorer-desktop/src-tauri/src/lib.rs", "utf8");
if (
  !tauri.includes("shell_show_download_in_folder") ||
  !tauri.includes("reveal_path_in_os_file_manager")
) {
  console.error("verify-shell-chrome-p3-s30: tauri show in folder missing");
  process.exit(1);
}

const chrome = readFileSync("apps/explorer-desktop/ui/shell-chrome.js", "utf8");
if (
  !chrome.includes("__lertivaShellShowDownloadInFolder") ||
  !chrome.includes("download-show-in-folder")
) {
  console.error("verify-shell-chrome-p3-s30: shelf show-in-folder UI missing");
  process.exit(1);
}

execSync("cargo test -p lertiva-shell s30_ --quiet", { stdio: "inherit" });

console.log("verify-shell-chrome-p3-s30: ok");

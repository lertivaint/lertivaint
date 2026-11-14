#!/usr/bin/env node
/**
 * Chrome P2 S22 — site başına zoom.
 */
import { readFileSync } from "node:fs";
import { execSync } from "node:child_process";

const doc = readFileSync("docs/SHELL_CHROME_P2.md", "utf8");
if (!doc.includes("**S22**") || !doc.includes("persist v14")) {
  console.error("verify-shell-chrome-p2-s22: doc incomplete");
  process.exit(1);
}

const lib = readFileSync("crates/lertiva-shell/src/lib.rs", "utf8");
const versionMatch = lib.match(/PERSIST_VERSION:\s*u32\s*=\s*(\d+)/);
const persistVersion = versionMatch ? Number(versionMatch[1]) : 0;
if (persistVersion < 14) {
  console.error("verify-shell-chrome-p2-s22: expected persist >= v14");
  process.exit(1);
}
if (lib.includes("site_zoom_stub")) {
  console.error("verify-shell-chrome-p2-s22: site_zoom_stub forbidden");
  process.exit(1);
}
if (!lib.includes("SiteZoomStore") || !lib.includes("sync_site_zoom_from_active_tab")) {
  console.error("verify-shell-chrome-p2-s22: site zoom wiring missing");
  process.exit(1);
}

const settings = readFileSync("crates/lertiva-shell/src/shell_settings.rs", "utf8");
if (!settings.includes("remember_site_zoom")) {
  console.error("verify-shell-chrome-p2-s22: missing remember_site_zoom");
  process.exit(1);
}

const ui = readFileSync("apps/explorer-desktop/ui/index.html", "utf8");
if (!ui.includes("settings-remember-site-zoom")) {
  console.error("verify-shell-chrome-p2-s22: settings UI missing");
  process.exit(1);
}

execSync("cargo test -p lertiva-shell s22_ --quiet", { stdio: "inherit" });

console.log("verify-shell-chrome-p2-s22: ok");

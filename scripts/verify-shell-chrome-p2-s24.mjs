#!/usr/bin/env node
/**
 * Chrome P2 S24 — remember site zoom kapatılınca hafızayı temizle.
 */
import { readFileSync } from "node:fs";
import { execSync } from "node:child_process";

const doc = readFileSync("docs/SHELL_CHROME_P2.md", "utf8");
if (!doc.includes("**S24**") || !doc.includes("persist v16")) {
  console.error("verify-shell-chrome-p2-s24: doc incomplete");
  process.exit(1);
}

const lib = readFileSync("crates/lertiva-shell/src/lib.rs", "utf8");
const versionMatch = lib.match(/PERSIST_VERSION:\s*u32\s*=\s*(\d+)/);
const persistVersion = versionMatch ? Number(versionMatch[1]) : 0;
if (persistVersion < 16) {
  console.error("verify-shell-chrome-p2-s24: expected persist >= v16");
  process.exit(1);
}
if (lib.includes("site_zoom_clear_stub")) {
  console.error("verify-shell-chrome-p2-s24: site_zoom_clear_stub forbidden");
  process.exit(1);
}
if (!lib.includes("clear_site_zoom") || !lib.includes("self.site_zoom.clear()")) {
  console.error("verify-shell-chrome-p2-s24: clear on settings toggle missing");
  process.exit(1);
}

const store = readFileSync("crates/lertiva-shell/src/site_zoom.rs", "utf8");
if (!store.includes("pub fn clear")) {
  console.error("verify-shell-chrome-p2-s24: SiteZoomStore::clear missing");
  process.exit(1);
}

execSync("cargo test -p lertiva-shell s24_ --quiet", { stdio: "inherit" });

console.log("verify-shell-chrome-p2-s24: ok");

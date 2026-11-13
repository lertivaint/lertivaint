#!/usr/bin/env node
/**
 * Chrome P8 S70 — ayarlar kısayol grubu.
 */
import { readFileSync } from "node:fs";
import { execSync } from "node:child_process";

const doc = readFileSync("docs/SHELL_CHROME_P8.md", "utf8");
if (!doc.includes("**S70**") || !doc.includes("persist v39")) {
  console.error("verify-shell-chrome-p8-s70: doc incomplete");
  process.exit(1);
}

const lib = readFileSync("crates/lertiva-shell/src/lib.rs", "utf8");
const versionMatch = lib.match(/PERSIST_VERSION:\s*u32\s*=\s*(\d+)/);
if (!versionMatch || Number(versionMatch[1]) !== 39) {
  console.error("verify-shell-chrome-p8-s70: expected persist v39");
  process.exit(1);
}
if (lib.includes("settings_shortcuts_group_stub")) {
  console.error("verify-shell-chrome-p8-s70: settings_shortcuts_group_stub forbidden");
  process.exit(1);
}

const html = readFileSync("apps/explorer-desktop/ui/index.html", "utf8");
if (!html.includes('id="shell-settings-shortcuts-group"')) {
  console.error("verify-shell-chrome-p8-s70: missing shortcuts fieldset");
  process.exit(1);
}

const spec = readFileSync("e2e/shell-keyboard-tour.spec.mjs", "utf8");
if (!spec.includes("P8 S70") || !spec.includes("shell-settings-shortcuts-group")) {
  console.error("verify-shell-chrome-p8-s70: tour spec incomplete");
  process.exit(1);
}

for (const ftl of ["en.ftl", "tr.ftl"]) {
  const text = readFileSync(`apps/explorer-desktop/ui/locales/${ftl}`, "utf8");
  if (!text.includes("shell-settings-shortcuts-heading")) {
    console.error(`verify-shell-chrome-p8-s70: missing i18n in ${ftl}`);
    process.exit(1);
  }
}

execSync("cargo test -p lertiva-shell s70_ --quiet", { stdio: "inherit" });

console.log("verify-shell-chrome-p8-s70: ok");

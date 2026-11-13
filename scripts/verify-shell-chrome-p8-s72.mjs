#!/usr/bin/env node
/**
 * Chrome P8 S72 — indirme ayarları fieldset.
 */
import { readFileSync } from "node:fs";
import { execSync } from "node:child_process";

const doc = readFileSync("docs/SHELL_CHROME_P8.md", "utf8");
if (!doc.includes("**S72**") || !doc.includes("persist v39")) {
  console.error("verify-shell-chrome-p8-s72: doc incomplete");
  process.exit(1);
}

const lib = readFileSync("crates/lertiva-shell/src/lib.rs", "utf8");
const versionMatch = lib.match(/PERSIST_VERSION:\s*u32\s*=\s*(\d+)/);
if (!versionMatch || Number(versionMatch[1]) !== 39) {
  console.error("verify-shell-chrome-p8-s72: expected persist v39");
  process.exit(1);
}
if (lib.includes("settings_downloads_group_stub")) {
  console.error("verify-shell-chrome-p8-s72: settings_downloads_group_stub forbidden");
  process.exit(1);
}

const html = readFileSync("apps/explorer-desktop/ui/index.html", "utf8");
const groupStart = html.indexOf('id="shell-settings-downloads-group"');
if (groupStart < 0) {
  console.error("verify-shell-chrome-p8-s72: missing downloads fieldset");
  process.exit(1);
}
const groupEnd = html.indexOf("</fieldset>", groupStart);
for (const id of [
  "settings-ask-where-save",
  "settings-download-dir",
  "settings-download-failed-enter-retries",
]) {
  const pos = html.indexOf(`id="${id}"`);
  if (pos < groupStart || pos > groupEnd) {
    console.error(`verify-shell-chrome-p8-s72: ${id} must be inside downloads group`);
    process.exit(1);
  }
}

const spec = readFileSync("e2e/shell-keyboard-tour.spec.mjs", "utf8");
if (!spec.includes("P8 S72") || !spec.includes("shell-settings-downloads-group")) {
  console.error("verify-shell-chrome-p8-s72: tour spec incomplete");
  process.exit(1);
}

for (const ftl of ["en.ftl", "tr.ftl"]) {
  const text = readFileSync(`apps/explorer-desktop/ui/locales/${ftl}`, "utf8");
  if (!text.includes("shell-settings-downloads-heading")) {
    console.error(`verify-shell-chrome-p8-s72: missing i18n in ${ftl}`);
    process.exit(1);
  }
}

execSync("cargo test -p lertiva-shell s72_ --quiet", { stdio: "inherit" });

console.log("verify-shell-chrome-p8-s72: ok");

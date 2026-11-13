#!/usr/bin/env node
/**
 * Chrome P9 S76 — kaydet eylemleri fieldset.
 */
import { readFileSync } from "node:fs";
import { execSync } from "node:child_process";

const doc = readFileSync("docs/SHELL_CHROME_P9.md", "utf8");
if (!doc.includes("**S76**") || !doc.includes("persist v39")) {
  console.error("verify-shell-chrome-p9-s76: doc incomplete");
  process.exit(1);
}

const lib = readFileSync("crates/lertiva-shell/src/lib.rs", "utf8");
const versionMatch = lib.match(/PERSIST_VERSION:\s*u32\s*=\s*(\d+)/);
if (!versionMatch || Number(versionMatch[1]) !== 39) {
  console.error("verify-shell-chrome-p9-s76: expected persist v39");
  process.exit(1);
}
if (lib.includes("settings_actions_group_stub")) {
  console.error("verify-shell-chrome-p9-s76: settings_actions_group_stub forbidden");
  process.exit(1);
}

const html = readFileSync("apps/explorer-desktop/ui/index.html", "utf8");
const groupStart = html.indexOf('id="shell-settings-actions-group"');
if (groupStart < 0) {
  console.error("verify-shell-chrome-p9-s76: missing actions fieldset");
  process.exit(1);
}
const groupEnd = html.indexOf("</fieldset>", groupStart);
const savePos = html.indexOf('id="shell-settings-save"', groupStart);
if (savePos < groupStart || savePos > groupEnd) {
  console.error("verify-shell-chrome-p9-s76: save button must be inside actions group");
  process.exit(1);
}

const spec = readFileSync("e2e/shell-keyboard-tour.spec.mjs", "utf8");
if (!spec.includes("P9 S76") || !spec.includes("shell-settings-actions-group")) {
  console.error("verify-shell-chrome-p9-s76: tour spec incomplete");
  process.exit(1);
}

for (const ftl of ["en.ftl", "tr.ftl"]) {
  const text = readFileSync(`apps/explorer-desktop/ui/locales/${ftl}`, "utf8");
  if (!text.includes("shell-settings-actions-heading")) {
    console.error(`verify-shell-chrome-p9-s76: missing i18n in ${ftl}`);
    process.exit(1);
  }
}

execSync("cargo test -p lertiva-shell s76_ --quiet", { stdio: "inherit" });

console.log("verify-shell-chrome-p9-s76: ok");

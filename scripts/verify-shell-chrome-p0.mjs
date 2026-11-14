#!/usr/bin/env node
/**
 * Chrome P0 (S12–S14) ürün kapısı.
 */
import { existsSync, readFileSync } from "node:fs";
import { execSync } from "node:child_process";

const modules = [
  "crates/lertiva-shell/src/closed_tabs.rs",
  "crates/lertiva-shell/src/bookmarks.rs",
  "crates/lertiva-shell/src/browsing_history.rs",
  "crates/lertiva-shell/src/site_permissions.rs",
];

for (const path of modules) {
  if (!existsSync(path)) {
    console.error(`verify-shell-chrome-p0: missing ${path}`);
    process.exit(1);
  }
}

const doc = readFileSync("docs/SHELL_CHROME_P0.md", "utf8");
for (const phase of ["S12", "S13", "S14"]) {
  if (!doc.includes(`**${phase}**`)) {
    console.error(`verify-shell-chrome-p0: SHELL_CHROME_P0.md missing ${phase}`);
    process.exit(1);
  }
}

const lib = readFileSync("crates/lertiva-shell/src/lib.rs", "utf8");
const persistMatch = lib.match(/PERSIST_VERSION: u32 = (\d+)/);
if (!persistMatch || Number(persistMatch[1]) < 9) {
  console.error("verify-shell-chrome-p0: expected persist >= v9");
  process.exit(1);
}

for (const test of ["s12_", "s13_", "s14_"]) {
  execSync(`cargo test -p lertiva-shell ${test} --quiet`, { stdio: "inherit" });
}

console.log("verify-shell-chrome-p0: ok");

#!/usr/bin/env node
/**
 * S10 — ürün hattı stub kilidi + D100 belge.
 */
import { existsSync, readFileSync, readdirSync } from "node:fs";
import path from "node:path";
import { execSync } from "node:child_process";

const docPath = "docs/SHELL_PRODUCT_D100.md";
if (!existsSync(docPath)) {
  console.error("verify-shell-product-s10: missing docs/SHELL_PRODUCT_D100.md");
  process.exit(1);
}
const doc = readFileSync(docPath, "utf8");
for (const section of [
  "Yasak tanımlayıcılar",
  "D100 dalında",
  "PERSIST_VERSION",
  "verify-b2-shell-e2e.mjs",
]) {
  if (!doc.includes(section)) {
    console.error(`verify-shell-product-s10: D100 doc missing section: ${section}`);
    process.exit(1);
  }
}

const roadmap = readFileSync("docs/SHELL_PRODUCT_100.md", "utf8");
if (!roadmap.includes("**S10**") || !roadmap.includes("✓")) {
  console.error("verify-shell-product-s10: S10 must be marked complete in SHELL_PRODUCT_100.md");
  process.exit(1);
}
for (const phase of ["S1", "S2", "S3", "S4", "S5", "S6", "S7", "S8", "S9", "S10"]) {
  const row = roadmap.includes(`**${phase}**`);
  if (!row) {
    console.error(`verify-shell-product-s10: missing phase row ${phase}`);
    process.exit(1);
  }
}

const shellDir = path.join("crates/lertiva-shell/src");
const forbidden = [
  "bookmark_bar_stub_status",
  "find_in_page_stub",
  "active_tab_group_stub",
  "tab_group_stub",
  "download_shelf_stub",
  "push_download_stub",
  "omnibox_suggest_stub",
  "omnibox_history_stub",
  "tab_pin_stub",
  "tab_drag_stub",
  "keyboard_tour_stub",
  "closed_tab_reopen_stub",
  "bookmark_folder_stub",
  "browsing_history_stub",
  "site_permission_stub",
];

function walkRustFiles(dir) {
  const out = [];
  for (const name of readdirSync(dir, { withFileTypes: true })) {
    const p = path.join(dir, name.name);
    if (name.isDirectory()) out.push(...walkRustFiles(p));
    else if (name.name.endsWith(".rs")) out.push(p);
  }
  return out;
}

function productionOnly(source) {
  const idx = source.indexOf("#[cfg(test)]");
  return idx >= 0 ? source.slice(0, idx) : source;
}

for (const file of walkRustFiles(shellDir)) {
  const text = productionOnly(readFileSync(file, "utf8"));
  for (const needle of forbidden) {
    if (text.includes(needle)) {
      console.error(`verify-shell-product-s10: forbidden ${needle} in ${file}`);
      process.exit(1);
    }
  }
}

execSync("cargo test -p lertiva-shell s10_ --quiet", { stdio: "inherit" });

console.log("verify-shell-product-s10: ok");

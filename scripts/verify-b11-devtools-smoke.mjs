#!/usr/bin/env node
/**
 * B11 — DevTools: UI opt-in, security doc, health smoke.
 */
import { existsSync, readFileSync } from "node:fs";
import { execSync } from "node:child_process";

for (const p of [
  "docs/DEVTOOLS_PRODUCT_B11.md",
  "docs/DEVTOOLS.md",
  "crates/lertiva-core/src/devtools.rs",
  "apps/explorer-desktop/ui/index.html",
  "apps/explorer-desktop/ui/main.js",
]) {
  if (!existsSync(p)) {
    console.error(`verify-b11-devtools-smoke: missing ${p}`);
    process.exit(1);
  }
}

const doc = readFileSync("docs/DEVTOOLS.md", "utf8");
if (!doc.includes("127.0.0.1") || !doc.includes("varsayılan olarak **kapalı")) {
  console.error("verify-b11-devtools-smoke: DEVTOOLS.md missing default-off security");
  process.exit(1);
}

const b11 = readFileSync("docs/DEVTOOLS_PRODUCT_B11.md", "utf8");
if (!b11.includes("verify-b11-devtools-smoke.mjs")) {
  console.error("verify-b11-devtools-smoke: product doc missing verifier reference");
  process.exit(1);
}

const html = readFileSync("apps/explorer-desktop/ui/index.html", "utf8");
for (const id of ["devtools-panel", "devtools-enable", "devtools-ack", "devtools-apply"]) {
  if (!html.includes(id)) {
    console.error(`verify-b11-devtools-smoke: index.html missing #${id}`);
    process.exit(1);
  }
}

const mainJs = readFileSync("apps/explorer-desktop/ui/main.js", "utf8");
const dockJs = readFileSync("apps/explorer-desktop/ui/shell-devtools-dock.js", "utf8");
const shellUi = `${mainJs}\n${dockJs}`;
for (const needle of [
  "set_devtools_user_enabled",
  "devtools_health_check",
  "initDevToolsSettings",
  "shell_open_page_devtools",
]) {
  const haystack = needle === "shell_open_page_devtools" ? shellUi : mainJs;
  if (!haystack.includes(needle)) {
    console.error(`verify-b11-devtools-smoke: shell UI missing ${needle}`);
    process.exit(1);
  }
}

const desktop = readFileSync("apps/explorer-desktop/src-tauri/src/lib.rs", "utf8");
for (const needle of ["set_devtools_user_enabled", "devtools_health_check"]) {
  if (!desktop.includes(needle)) {
    console.error(`verify-b11-devtools-smoke: Tauri missing ${needle}`);
    process.exit(1);
  }
}

const rust = readFileSync("crates/lertiva-core/src/devtools.rs", "utf8");
for (const needle of ["set_user_devtools_enabled", "devtools_health_check", "b11_health_reports_tcp"]) {
  if (!rust.includes(needle)) {
    console.error(`verify-b11-devtools-smoke: devtools.rs missing ${needle}`);
    process.exit(1);
  }
}

execSync("cargo test -p lertiva-core b11_ -q", { stdio: "inherit" });
execSync("node scripts/verify-e11-devtools.mjs", { stdio: "inherit" });

console.log("verify-b11-devtools-smoke: ok");

#!/usr/bin/env node
/**
 * Explorer araç çubuğu sözleşmesi — yıldız, +, ⋮ menü kırılmalarını CI/Mac öncesi yakalar.
 */
import { existsSync, readFileSync } from "node:fs";
import { execSync } from "node:child_process";

const errors = [];
const UI = "apps/explorer-desktop/ui";

function mustExist(path) {
  if (!existsSync(path)) errors.push(`missing file: ${path}`);
}

mustExist(`${UI}/shell-actions-registry.js`);
mustExist(`${UI}/chrome-toolbar-boot.js`);
mustExist(`${UI}/chrome-overflow-boot.js`);

const html = readFileSync(`${UI}/index.html`, "utf8");
const mainIdx = html.indexOf('type="module" src="main.js"');
const bootScripts = [
  "shell-actions-registry.js",
  "chrome-toolbar-boot.js",
  "chrome-overflow-boot.js",
];
for (const name of bootScripts) {
  if (!html.includes(name)) {
    errors.push(`index.html missing script: ${name}`);
    continue;
  }
  const idx = html.indexOf(name);
  if (mainIdx >= 0 && (idx < 0 || idx > mainIdx)) {
    errors.push(`${name} must load before main.js module`);
  }
}

if (html.includes("data-overflow-target")) {
  errors.push("data-overflow-target forbidden (use data-shell-action + shell registry)");
}

const menuActions = [...html.matchAll(/data-shell-action="([^"]+)"/g)].map((m) => m[1]);
const requiredMenuActions = [
  "home",
  "createBookmarkFolder",
  "openHistoryPanel",
  "openSitePermissionsPanel",
  "openShellSettingsPanel",
  "tabGroupAdd",
  "tabPinActive",
  "downloadActive",
];
for (const action of requiredMenuActions) {
  if (!menuActions.includes(action)) {
    errors.push(`overflow menu missing data-shell-action="${action}"`);
  }
}

if (!html.includes('id="bookmark-folder-dialog"')) {
  errors.push("bookmark-folder-dialog missing (no window.prompt on macOS)");
}
if (!html.includes('id="tab-group-dialog"')) {
  errors.push("tab-group-dialog missing (no window.prompt for tab groups on macOS)");
}

const css = readFileSync(`${UI}/product-premium.css`, "utf8");
if (!css.includes(".chrome-lite-dialog:not([open])")) {
  errors.push("chrome-lite-dialog must hide when closed (WebKit shows inline otherwise)");
}

const toolbarBoot = readFileSync(`${UI}/chrome-toolbar-boot.js`, "utf8");
if (!toolbarBoot.includes('"addBookmark"') && !toolbarBoot.includes("'addBookmark'")) {
  errors.push("chrome-toolbar-boot must call addBookmark");
}
if (!toolbarBoot.includes("newTab")) {
  errors.push("chrome-toolbar-boot must call newTab");
}

const overflowBoot = readFileSync(`${UI}/chrome-overflow-boot.js`, "utf8");
if (!overflowBoot.includes("data-shell-action")) {
  errors.push("chrome-overflow-boot must wire data-shell-action");
}

const mainJs = readFileSync(`${UI}/main.js`, "utf8");
for (const reg of [
  'RegisterShellAction?.("addBookmark"',
  'RegisterShellAction?.("newTab"',
  'RegisterShellAction?.("createBookmarkFolder"',
]) {
  if (!mainJs.includes(reg)) {
    errors.push(`main.js missing ${reg}`);
  }
}
if (mainJs.includes('getElementById("bookmark-add")?.addEventListener') &&
    !mainJs.includes("chrome-toolbar-boot")) {
  errors.push("bookmark-add listener should live in chrome-toolbar-boot.js, not main.js");
}
if (/shellActionTabGroupAdd[\s\S]{0,200}window\.prompt/.test(mainJs)) {
  errors.push("tabGroupAdd must not use window.prompt (use tab-group-dialog)");
}

const pkg = readFileSync("scripts/package-macos-unsigned-dmg.sh", "utf8");
for (const name of bootScripts) {
  if (!pkg.includes(name)) {
    errors.push(`package-macos-unsigned-dmg.sh must touch ${name}`);
  }
}

const cargoVer =
  readFileSync("apps/explorer-desktop/src-tauri/Cargo.toml", "utf8").match(
    /^version = "(.*)"/m,
  )?.[1] ?? "";
const tauriVer = JSON.parse(
  readFileSync("apps/explorer-desktop/src-tauri/tauri.conf.json", "utf8"),
).version;
if (cargoVer !== tauriVer) {
  errors.push(`Cargo.toml version ${cargoVer} != tauri.conf.json ${tauriVer}`);
}

const manifest = JSON.parse(
  readFileSync("deploy/lertivault-xyz/releases/manifest.json", "utf8"),
);
const vitrinVer = manifest.product?.vitrinProductVersion ?? "";
if (cargoVer && vitrinVer && cargoVer !== vitrinVer) {
  errors.push(
    `Cargo ${cargoVer} != vitrinProductVersion ${vitrinVer} — run: node scripts/render-vitrin-home.mjs`,
  );
}

for (const key of [
  "bookmark-added-toast",
  "bookmark-already-saved",
  "bookmark-folder-created",
  "dialog-cancel",
  "dialog-ok",
  "tab-group-created",
]) {
  for (const loc of ["tr.ftl", "en.ftl"]) {
    const body = readFileSync(`${UI}/locales/${loc}`, "utf8");
    if (!body.includes(`${key} =`)) {
      errors.push(`locales/${loc} missing ${key}`);
    }
  }
}

try {
  execSync("node scripts/verify-omnibox-chrome-parity.mjs", { stdio: "pipe" });
} catch {
  errors.push("verify-omnibox-chrome-parity.mjs failed");
}

if (errors.length) {
  console.error("verify-explorer-toolbar-contract: FAIL");
  for (const e of errors) console.error(`  - ${e}`);
  process.exit(1);
}
console.log("verify-explorer-toolbar-contract: ok");
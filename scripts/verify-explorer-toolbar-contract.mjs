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
mustExist(`${UI}/explorer-tab-emergency-boot.js`);

const html = readFileSync(`${UI}/index.html`, "utf8");
const mainModuleMatch = html.match(
  /type="module"\s+src="main\.js\?v=([^"]+)"/,
);
const mainIdx = mainModuleMatch ? html.indexOf(mainModuleMatch[0]) : -1;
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
  "openNewWindow",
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
if (!/id="bookmark-folder-dialog"[^>]*\shidden/.test(html)) {
  errors.push('bookmark-folder-dialog must have hidden attribute by default');
}
if (!html.includes('id="tab-group-dialog"')) {
  errors.push("tab-group-dialog missing (no window.prompt for tab groups on macOS)");
}
if (!/id="tab-group-dialog"[^>]*\shidden/.test(html)) {
  errors.push('tab-group-dialog must have hidden attribute by default');
}
const mainIdxDialog = html.indexOf('id="bookmark-folder-dialog"');
const mainClose = html.lastIndexOf("</main>");
if (mainClose >= 0 && mainIdxDialog >= 0 && mainIdxDialog < mainClose) {
  errors.push("chrome-lite-dialog elements must be after </main> (out of page flow)");
}

const baseCss = readFileSync(`${UI}/styles.css`, "utf8");
if (!baseCss.includes("dialog.chrome-lite-dialog[hidden]")) {
  errors.push("styles.css must hide dialog.chrome-lite-dialog[hidden] (WebKit fallback)");
}

const css = readFileSync(`${UI}/product-premium.css`, "utf8");
if (!css.includes(".chrome-lite-dialog:not([open])")) {
  errors.push("chrome-lite-dialog must hide when closed (WebKit shows inline otherwise)");
}
if (!css.includes("data-explorer-devpanels")) {
  errors.push("premium shell must hide integrations-drawer unless data-explorer-devpanels=1");
}

const toolbarBoot = readFileSync(`${UI}/chrome-toolbar-boot.js`, "utf8");
if (!toolbarBoot.includes('"addBookmark"') && !toolbarBoot.includes("'addBookmark'")) {
  errors.push("chrome-toolbar-boot must call addBookmark");
}
if (toolbarBoot.includes('invoke("new_tab"')) {
  errors.push("chrome-toolbar-boot must not invoke new_tab directly (use main.js runNavigate)");
}

const overflowBoot = readFileSync(`${UI}/chrome-overflow-boot.js`, "utf8");
if (!overflowBoot.includes("data-shell-action")) {
  errors.push("chrome-overflow-boot must wire data-shell-action");
}

const liteDialogBoot = readFileSync(`${UI}/chrome-lite-dialog-boot.js`, "utf8");
if (!liteDialogBoot.includes("createBookmarkFolder") || !liteDialogBoot.includes("tabGroupAdd")) {
  errors.push("chrome-lite-dialog-boot must wire folder + tab group dialogs");
}
if (!liteDialogBoot.includes("chrome-lite-dialog-surface-open") || !liteDialogBoot.includes("chrome-lite-dialog-scrim")) {
  errors.push("chrome-lite-dialog-boot must use WKWebView scrim overlay");
}
if (!html.includes('id="chrome-lite-dialog-scrim"')) {
  errors.push("index.html: chrome-lite-dialog-scrim missing");
}
if (!html.includes("chrome-lite-dialog-boot.js")) {
  errors.push("index.html must load chrome-lite-dialog-boot.js before main.js");
}

const registry = readFileSync(`${UI}/shell-actions-registry.js`, "utf8");
if (!registry.includes("createBookmarkFolder") || !registry.includes("tabGroupAdd")) {
  errors.push("shell-actions-registry must register createBookmarkFolder and tabGroupAdd");
}

const mainJs = readFileSync(`${UI}/main.js`, "utf8");
if (mainJs.includes('window.prompt(t("bookmark-folder-prompt")')) {
  errors.push("bookmark folder must not use window.prompt");
}
if (mainJs.includes('window.prompt(t("tab-group-prompt")')) {
  errors.push("tab group must not use window.prompt");
}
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
if (!mainJs.includes('getElementById("new-tab")?.addEventListener')) {
  errors.push("main.js must wire #new-tab to shellActionNewTab");
}
if (/^\s*await initI18n\(\)/m.test(mainJs)) {
  errors.push("main.js must not top-level await initI18n before shell handlers (use i18nReady)");
}
if (/^await /m.test(mainJs)) {
  errors.push("main.js must not use top-level await (Safari 14 / Big Sur WKWebView)");
}
const shellBootAsync =
  mainJs.includes("void (async () =>") &&
  (mainJs.includes("await bootstrapShellSession()") ||
    mainJs.includes("await bootstrapShellSessionWithTimeout("));
if (!shellBootAsync) {
  errors.push("main.js must bootstrap via async IIFE (Big Sur no top-level await)");
}
if (!mainJs.includes("const i18nReady = initI18n()") || !mainJs.includes("await i18nReady")) {
  errors.push("main.js must defer initI18n via i18nReady before bootstrapShellSession");
}
if (!mainJs.includes("initLocaleDependentUi") || !mainJs.includes("await initEngineGateBanner()")) {
  errors.push("main.js must call initEngineGateBanner inside initLocaleDependentUi after i18nReady");
}
if (/void\s+initEngineGateBanner\s*\(/.test(mainJs)) {
  errors.push("main.js must not void initEngineGateBanner (i18n race)");
}
if (!mainJs.includes('dataset.shellBootComplete = "1"')) {
  errors.push("main.js must set data-shell-boot-complete after bootstrapShellSession");
}
if (!mainModuleMatch) {
  errors.push('index.html must load main.js with ?v= cache buster (type="module" src="main.js?v=…")');
}
const libRs = readFileSync("apps/explorer-desktop/src-tauri/src/lib.rs", "utf8");
const uiQuery = libRs.match(/SHELL_UI_MAIN_CACHE_QUERY:\s*&str\s*=\s*"([^"]+)"/s)?.[1];
if (uiQuery && mainModuleMatch && mainModuleMatch[1] !== uiQuery) {
  errors.push(
    `index.html main.js?v=${mainModuleMatch[1]} != SHELL_UI_MAIN_CACHE_QUERY ${uiQuery}`,
  );
}
if (!mainJs.includes("ensureNavigateShell") || !mainJs.includes('invoke("shell_snapshot")')) {
  errors.push("main.js must fall back to shell_snapshot when navigate omits shell");
}
if (!mainJs.includes("syncShellNtpState") || !mainJs.includes("dataset.shellNtp")) {
  errors.push("main.js must sync data-shell-ntp for local start / new tab");
}
if (!css.includes("data-shell-ntp")) {
  errors.push("product-premium.css must style data-shell-ntp viewport");
}
if (!existsSync(`${UI}/ntp-premium.css`)) {
  errors.push("ntp-premium.css missing (start.html NTP iframe)");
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
  "bookmark-folder-created-hint",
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
#!/usr/bin/env node
/** CPF-4 Chrome görsel parity — açık overflow + tam sayfa ayarlar (premium-v2 üzerine). */
import fs from "node:fs";
import path from "node:path";
import { fileURLToPath } from "node:url";
import { execSync } from "node:child_process";

const root = path.resolve(path.dirname(fileURLToPath(import.meta.url)), "..");
const contract = "cpf4-chrome-visual-parity-v1";
const errors = [];

for (const rel of [
  "apps/explorer-desktop/ui/product-chrome-visual-parity.css",
  "apps/explorer-desktop/ui/index.html",
  "apps/explorer-desktop/ui/shell-chrome.js",
  "apps/explorer-desktop/ui/main.js",
  "e2e/cpf4-chrome-visual-parity-ui.spec.mjs",
]) {
  if (!fs.existsSync(path.join(root, rel))) {
    errors.push(`missing ${rel}`);
  }
}

const html = fs.readFileSync(path.join(root, "apps/explorer-desktop/ui/index.html"), "utf8");
if (!html.includes('data-chrome-visual-parity="1"')) {
  errors.push("index.html: data-chrome-visual-parity=1 missing");
}
if (!html.includes("product-chrome-visual-parity.css")) {
  errors.push("index.html: product-chrome-visual-parity.css link missing");
}
if (!html.includes("chrome-overflow-chrome-catalog")) {
  errors.push("index.html: chrome-overflow-chrome-catalog menu missing");
}

const css = fs.readFileSync(
  path.join(root, "apps/explorer-desktop/ui/product-chrome-visual-parity.css"),
  "utf8",
);
const js = fs.readFileSync(path.join(root, "apps/explorer-desktop/ui/shell-chrome.js"), "utf8");
if (!css.includes("background: #fff") || !css.includes("#shell-settings-panel")) {
  errors.push("product-chrome-visual-parity.css: core chrome light rules missing");
}
if (
  !css.includes("chrome-settings-card") ||
  !css.includes("shell-settings-chrome-relaunch") ||
  (!css.includes("position: fixed !important") && !css.includes("position: absolute !important"))
) {
  errors.push("product-chrome-visual-parity.css: chrome settings embed surface rules missing");
}
if (!js.includes("CHROME_PARITY_SETTINGS_PAGE_INERT")) {
  errors.push("shell-chrome.js: CHROME_PARITY_SETTINGS_PAGE_INERT missing");
}
if (!html.includes("cpf4-chrome-visual-parity-v12")) {
  errors.push("index.html: product-chrome-visual-parity.css must be cache-busted v12+");
}
if (!html.includes("chrome-profile-menu")) {
  errors.push("index.html: chrome-profile-menu missing (Chrome profile popover)");
}
if (!html.includes("chrome-profile-menu-boot.js")) {
  errors.push("index.html: chrome-profile-menu-boot.js script missing");
}
if (!css.includes(".chrome-overflow-default-browser-promo")) {
  errors.push("product-chrome-visual-parity.css: default browser overflow promo missing");
}
if (!css.includes(".chrome-profile-menu-card")) {
  errors.push("product-chrome-visual-parity.css: chrome profile menu styles missing");
}
if (!js.includes("initChromeProfileMenu")) {
  errors.push("shell-chrome.js: initChromeProfileMenu missing");
}
if (!html.includes("chrome-overflow-dots")) {
  errors.push("index.html: chrome-overflow-dots (Chrome ⋮) missing on overflow toggle");
}
if (!css.includes(".chrome-overflow-dots")) {
  errors.push("product-chrome-visual-parity.css: chrome-overflow-dots parity styles missing");
}
if (!css.includes('[data-chrome-visual-parity="1"] .toolbar-actions-proxy')) {
  errors.push("product-chrome-visual-parity.css: overflow-only toolbar rule missing");
}
if (css.includes(".chrome-overflow-lertiva-only {\n  display: none")) {
  errors.push("product-chrome-visual-parity.css: must not hide chrome-overflow-lertiva-only");
}
if (!html.includes("chrome-overflow-product-ribbon")) {
  errors.push("index.html: chrome-overflow-product-ribbon missing (version in ⋮ menu)");
}
if (!html.includes('data-shell-action="openPageDevToolsDock"')) {
  errors.push("index.html: openPageDevToolsDock overflow item missing");
}
if (!js.includes("chromeToolbarOverflowOnly")) {
  errors.push("shell-chrome.js: chromeToolbarOverflowOnly trailing layout missing");
}
if (!html.includes('id="settings-profile-summary"')) {
  errors.push("index.html: settings-profile-summary missing (profile depth ship)");
}
if (!html.includes("cpf4-profile-depth-ship")) {
  errors.push("index.html: data-cpf4-profile-depth-ship marker missing");
}
if (!html.includes('data-cpf4-profile-summary-extensions="1"')) {
  errors.push("index.html: data-cpf4-profile-summary-extensions marker missing");
}
if (!html.includes('id="settings-profile-summary-extensions"')) {
  errors.push("index.html: settings-profile-summary-extensions missing");
}
if (!html.includes('id="shell-profile-export-bundle"')) {
  errors.push("index.html: shell-profile-export-bundle missing");
}
if (!html.includes("0.0.144-chrome-downloads-page-7ba5")) {
  errors.push(
    "index.html: shell UI ship wave must be 0.0.144-chrome-downloads-page-7ba5",
  );
}
if (!html.includes('data-cpf4-settings-tree-v2-s1')) {
  errors.push("index.html: settings tree S1 split markers missing");
}
if (!html.includes('data-cpf4-settings-tree-v2-s2="cpf4-settings-tree-v2-s2-privacy"')) {
  errors.push("index.html: settings tree S2 privacy marker missing");
}
if (!html.includes('data-cpf4-settings-tree-v2-s3="cpf4-settings-tree-v2-s3-account-autofill"')) {
  errors.push("index.html: settings tree S3 account/autofill marker missing");
}
if (!html.includes('data-cpf4-settings-tree-v2-s5="cpf4-settings-tree-v2-s5-misc"')) {
  errors.push("index.html: settings tree S5 misc marker missing");
}
if (!html.includes('data-cpf4-settings-tree-v2-s6="cpf4-settings-tree-v2-s6-accessibility"')) {
  errors.push("index.html: settings tree S6 accessibility marker missing");
}
if (!html.includes('data-cpf4-settings-tree-v2-s4="cpf4-settings-tree-v2-s4-languages"')) {
  errors.push("index.html: settings tree S4 languages marker missing");
}
if (!js.includes("initChromeSettingsLanguagesDepth")) {
  errors.push("shell-chrome.js: initChromeSettingsLanguagesDepth missing");
}
if (!js.includes("initChromeSettingsTreeS5Misc")) {
  errors.push("shell-chrome.js: initChromeSettingsTreeS5Misc missing");
}
if (!js.includes("initChromeSettingsAccessibilityDepth")) {
  errors.push("shell-chrome.js: initChromeSettingsAccessibilityDepth missing");
}
if (!html.includes('data-cpf4-settings-tree-v2-skeleton="shell-settings-tree-v2-skeleton-v1"')) {
  errors.push("index.html: settings tree v2 skeleton stamp missing");
}
if (!html.includes('id="shell-settings-open-proxy"')) {
  errors.push("index.html: shell-settings-open-proxy missing");
}
if (!js.includes('scrollSettingsCategoryTarget("shell-settings-extensions-group")')) {
  errors.push("shell-chrome.js: extensions menu must scroll shell-settings-extensions-group");
}
if (!html.includes('id="shell-settings-extensions-group"')) {
  errors.push("index.html: shell-settings-extensions-group missing");
}
for (const needle of [
  "openChromeDownloadsFromMenu",
  "openChromeExtensionsFromMenu",
  "openChromeDownloadsMenu",
  "openChromeExtensionsMenu",
  "chromeVisualParityFullPageSettings",
  "syncChromeVisualParitySettingsEmbed",
  "CHROME_PARITY_SETTINGS_KEEP_ACTIVE",
  "syncChromeSettingsCategoryPane",
  "chromeSettingsSinglePaneActive",
  "initChromeSettingsInstantSave",
  "syncChromeSettingsHardwareRelaunch",
  "syncChromeSettingsPanelViewportMount",
  "syncChromeSettingsPaneChromeStyle",
  "resyncChromeSettingsEmbedIfOpen",
  "chromeSettingsParityOpenPanelId",
  "prepareChromeSettingsParityBeforeOpen",
]) {
  if (!js.includes(needle)) {
    errors.push(`shell-chrome.js: missing ${needle}`);
  }
}
if (!js.includes('chromeSettingsParityOpenPanelId(null) === "shell-settings-panel"')) {
  errors.push("shell-chrome.js: W18 must resync chrome settings embed when open");
}

const mainJs = fs.readFileSync(path.join(root, "apps/explorer-desktop/ui/main.js"), "utf8");
if (!mainJs.includes("cpf4ChromeVisualParityContract")) {
  errors.push("main.js: cpf4ChromeVisualParity bootstrap marker missing");
}
if (!mainJs.includes("openPageDevToolsDock")) {
  errors.push("main.js: openPageDevToolsDock shell action missing");
}
if (!js.includes("chrome-overflow-zoom-indicator")) {
  errors.push("shell-chrome.js: chrome-overflow-zoom-indicator sync missing");
}
if (!html.includes('id="chrome-tab-search-scrim"')) {
  errors.push("index.html: chrome-tab-search-scrim missing");
}
if (!js.includes("chrome-tab-search-result-title")) {
  errors.push("shell-chrome.js: chrome tab search result title/url rows missing");
}
if (!html.includes("downloads.html")) {
  errors.push("index.html: downloads.html chrome://downloads page missing");
}
if (!html.includes("history.html")) {
  errors.push("index.html: history.html chrome://history page missing");
}
if (!fs.existsSync(path.join(root, "apps/explorer-desktop/ui/permissions.html"))) {
  errors.push("permissions.html: chrome://settings/content page missing");
}
if (!js.includes("PRODUCT_DOWNLOADS_HOME")) {
  errors.push("shell-chrome.js: PRODUCT_DOWNLOADS_HOME missing");
}
if (!js.includes("PRODUCT_HISTORY_HOME")) {
  errors.push("shell-chrome.js: PRODUCT_HISTORY_HOME missing");
}
if (!js.includes("PRODUCT_PERMISSIONS_HOME")) {
  errors.push("shell-chrome.js: PRODUCT_PERMISSIONS_HOME missing");
}
const registry = fs.readFileSync(path.join(root, "apps/explorer-desktop/ui/shell-actions-registry.js"), "utf8");
if (!registry.includes("openChromeDownloadsMenu")) {
  errors.push("shell-actions-registry.js: early openChromeDownloadsMenu missing");
}
if (!registry.includes("openChromeHistoryMenu")) {
  errors.push("shell-actions-registry.js: early openChromeHistoryMenu missing");
}
if (!registry.includes("openChromeSitePermissionsMenu")) {
  errors.push("shell-actions-registry.js: early openChromeSitePermissionsMenu missing");
}
if (!js.includes('data-chrome-tab-search-premium", "1"')) {
  errors.push("shell-chrome.js: data-chrome-tab-search-premium marker missing");
}
if (!css.includes(".chrome-tab-search-field")) {
  errors.push("product-chrome-visual-parity.css: chrome tab search field styles missing");
}

if (errors.length) {
  console.error("verify-cpf4-chrome-visual-parity-ui: FAIL");
  for (const e of errors) console.error(`  - ${e}`);
  process.exit(1);
}

let runPlaywright = false;
try {
  execSync("bash scripts/playwright-smoke-available.sh", { stdio: "pipe", cwd: root });
  runPlaywright = fs.existsSync(path.join(root, "playwright.config.mjs"));
} catch {
  console.warn("verify-cpf4-chrome-visual-parity-ui: Playwright atlandı");
}
if (runPlaywright) {
  if (process.env.CI) {
    execSync("npx playwright install chromium", { stdio: "inherit", cwd: root });
  }
  const pwEnv = { ...process.env };
  delete pwEnv.CI;
  execSync(
    "npx playwright test e2e/cpf4-chrome-visual-parity-ui.spec.mjs --config playwright.config.mjs",
    { stdio: "inherit", cwd: root, env: pwEnv },
  );
}

console.log(`verify-cpf4-chrome-visual-parity-ui: ok (${contract})`);
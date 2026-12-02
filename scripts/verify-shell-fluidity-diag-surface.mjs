#!/usr/bin/env node
/** Kabuk içi CPF-3 akıcılık diagnostik yüzeyi. */
import fs from "node:fs";
import path from "node:path";
import { fileURLToPath } from "node:url";
import { verifyExplorerShellFixWaveInLib } from "./lib/explorer-shell-fix-wave.mjs";

const root = path.resolve(path.dirname(fileURLToPath(import.meta.url)), "..");
const errors = [];

const html = fs.readFileSync(
  path.join(root, "apps/explorer-desktop/ui/index.html"),
  "utf8",
);
const lib = fs.readFileSync(
  path.join(root, "apps/explorer-desktop/src-tauri/src/lib.rs"),
  "utf8",
);
const chrome = fs.readFileSync(
  path.join(root, "apps/explorer-desktop/ui/shell-chrome.js"),
  "utf8",
);
const cargo = fs.readFileSync(
  path.join(root, "apps/explorer-desktop/src-tauri/Cargo.toml"),
  "utf8",
);
const trFtl = fs.readFileSync(
  path.join(root, "apps/explorer-desktop/ui/locales/tr.ftl"),
  "utf8",
);

if (!html.includes('data-shell-fluidity-diag-contract="shell-fluidity-diag-v1"')) {
  errors.push("index.html: diag contract");
}
if (!html.includes("id=\"shell-fluidity-diag-refresh\"")) {
  errors.push("index.html: refresh button");
}
if (!lib.includes('SHELL_FLUIDITY_DIAG_SURFACE_CONTRACT: &str = "shell-fluidity-diag-v1"')) {
  errors.push("lib.rs: diag contract");
}
if (!lib.includes("fn shell_open_web_inspector")) {
  errors.push("lib.rs: shell_open_web_inspector");
}
if (!chrome.includes("initShellFluidityDiagSurface")) {
  errors.push("shell-chrome.js: initShellFluidityDiagSurface");
}
if (!html.includes("id=\"shell-fluidity-diag-devtools\"")) {
  errors.push("index.html: devtools parity button");
}
if (!chrome.includes("shell_devtools_parity_status")) {
  errors.push("shell-chrome.js: devtools parity diag invoke");
}
if (!lib.includes("fn shell_export_devtools_parity_status_json")) {
  errors.push("lib.rs: shell_export_devtools_parity_status_json");
}
const boot = fs.readFileSync(
  path.join(root, "apps/explorer-desktop/ui/shell-fluidity-diag-boot.js"),
  "utf8",
);
if (!html.includes("shell-fluidity-diag-boot.js")) {
  errors.push("index.html: shell-fluidity-diag-boot.js script");
}
if (!html.includes("id=\"shell-fluidity-diag-toolbar\"")) {
  errors.push("index.html: Hz toolbar button");
}
if (!boot.includes("__lertivaOpenFluidityDiag")) {
  errors.push("shell-fluidity-diag-boot.js: open fluidity page");
}
if (!boot.includes("__lertivaFluidityDiagRunPane")) {
  errors.push("shell-fluidity-diag-boot.js: pane runner");
}
if (!fs.existsSync(path.join(root, "apps/explorer-desktop/ui/fluidity.html"))) {
  errors.push("fluidity.html: chrome internal page");
}
if (!boot.includes("INSPECTOR_CONSOLE_READONLY_HINT")) {
  errors.push("shell-fluidity-diag-boot.js: inspector readonly hint");
}
if (!boot.includes("FLUIDITY_HZ_FIELD_HINT")) {
  errors.push("shell-fluidity-diag-boot.js: fluidity hz field hint");
}
if (!boot.includes("zsh terminaline yapıştırmayın")) {
  errors.push("shell-fluidity-diag-boot.js: zsh paste warning");
}
if (!html.includes("id=\"shell-fluidity-diag-overflow\"")) {
  errors.push("index.html: overflow Hz entry");
}
if (!html.includes("id=\"chrome-overflow-fluidity-flyout\"")) {
  errors.push("index.html: Akıcılık overflow flyout");
}
verifyExplorerShellFixWaveInLib(lib, errors);
const uiQuery = lib.match(/SHELL_UI_MAIN_CACHE_QUERY:\s*&str\s*=\s*"([^"]+)"/s)?.[1];
const mainJsV = html.match(/main\.js\?v=([^"]+)/)?.[1];
if (uiQuery && mainJsV && mainJsV !== uiQuery) {
  errors.push(`index.html main.js?v=${mainJsV} != SHELL_UI_MAIN_CACHE_QUERY ${uiQuery}`);
}
if (!lib.includes("fn shell_export_osr_fluidity_status_json")) {
  errors.push("lib.rs: shell_export_osr_fluidity_status_json");
}
if (!lib.includes("fn shell_fluidity_status_history")) {
  errors.push("lib.rs: shell_fluidity_status_history");
}
if (!lib.includes("CPF3_FLUIDITY_STATUS_HISTORY_CONTRACT")) {
  errors.push("lib.rs: CPF3_FLUIDITY_STATUS_HISTORY_CONTRACT");
}
if (!boot.includes("shell_fluidity_status_history")) {
  errors.push("shell-fluidity-diag-boot.js: status history pane");
}
if (!lib.includes("fn shell_export_runtime_diag_json")) {
  errors.push("lib.rs: shell_export_runtime_diag_json");
}
if (!lib.includes("devtools_console_readonly")) {
  errors.push("lib.rs: devtools_console_readonly");
}
if (!boot.includes("shell_runtime_diag")) {
  errors.push("shell-fluidity-diag-boot.js: shell_runtime_diag");
}
const fluidityPage = fs.readFileSync(
  path.join(root, "apps/explorer-desktop/ui/chrome-fluidity-page.js"),
  "utf8",
);
const fluidityHtml = fs.readFileSync(
  path.join(root, "apps/explorer-desktop/ui/fluidity.html"),
  "utf8",
);
if (!fluidityHtml.includes("id=\"chrome-fluidity-summary\"")) {
  errors.push("fluidity.html: premium summary band");
}
if (!fluidityPage.includes('id: "status"')) {
  errors.push("chrome-fluidity-page.js: performans tab");
}
if (!fluidityPage.includes("DEFAULT_PANE = \"status\"")) {
  errors.push("chrome-fluidity-page.js: default performans pane");
}
if (!fluidityPage.includes("renderCompare")) {
  errors.push("chrome-fluidity-page.js: baseline compare");
}
if (!fluidityPage.includes("renderSystemCallouts")) {
  errors.push("chrome-fluidity-page.js: system callouts P2");
}
if (!fluidityPage.includes("renderTrend")) {
  errors.push("chrome-fluidity-page.js: export trend P3");
}
if (!fluidityPage.includes("mergeLabels")) {
  errors.push("chrome-fluidity-page.js: embedded i18n P4");
}
if (!chrome.includes("buildChromeFluidityPageLabels")) {
  errors.push("shell-chrome.js: fluidity embedded labels");
}
if (!chrome.includes("operator: shellSettingsShowOperatorDiag()")) {
  errors.push("shell-chrome.js: fluidity operator sync P5/P6");
}
if (!fluidityPage.includes("CONSUMER_PANE_IDS")) {
  errors.push("chrome-fluidity-page.js: consumer pane gate P5");
}
if (!fluidityPage.includes("fluidityOperatorSurface")) {
  errors.push("chrome-fluidity-page.js: operator surface P6");
}
if (!trFtl.includes("chrome-fluidity-consumer-hint")) {
  errors.push("tr.ftl: fluidity consumer hint");
}
if (!html.includes("data-fluidity-pane-consumer")) {
  errors.push("index.html: overflow consumer fluidity panes");
}
if (!fs.existsSync(path.join(root, "apps/explorer-desktop/ui/chrome-embedded-page-dark.css"))) {
  errors.push("chrome-embedded-page-dark.css: downloads/fluidity dark parity");
}
if (!trFtl.includes("chrome-fluidity-tab-status")) {
  errors.push("tr.ftl: chrome-fluidity tab labels");
}
if (!fluidityPage.includes('id: "copy"')) {
  errors.push("chrome-fluidity-page.js: copy tab");
}
if (!chrome.includes("isProductFluidityLocation")) {
  errors.push("shell-chrome.js: isProductFluidityLocation");
}
if (!boot.includes("shell_export_developer_cursor_bundle_json")) {
  errors.push("shell-fluidity-diag-boot.js: cursor bundle");
}
if (!lib.includes("SHELL_DEVELOPER_CURSOR_BUNDLE_CONTRACT")) {
  errors.push("lib.rs: developer cursor bundle contract");
}
if (!cargo.includes('features = ["devtools"]')) {
  errors.push("Cargo.toml: tauri devtools feature");
}
if (!lib.includes('CPF3_FLUIDITY_CHROME_PREMIUM_CONTRACT: &str = "cpf3-fluidity-chrome-premium-v1"')) {
  errors.push("lib.rs: CPF3_FLUIDITY_CHROME_PREMIUM_CONTRACT");
}
if (
  !fluidityHtml.includes(
    'data-chrome-fluidity-premium-contract="cpf3-fluidity-chrome-premium-v1"',
  )
) {
  errors.push("fluidity.html: premium contract marker");
}
if (uiQuery && !fluidityHtml.includes(`chrome-fluidity-page.js?v=${uiQuery}`)) {
  errors.push(`fluidity.html: chrome-fluidity-page.js?v= must match SHELL_UI_MAIN_CACHE_QUERY (${uiQuery})`);
}
if (!lib.includes("mod operator_agent_terminal")) {
  errors.push("lib.rs: operator_agent_terminal module");
}
if (!lib.includes('SHELL_OPERATOR_AGENT_TERMINAL_CONTRACT: &str =')) {
  errors.push("lib.rs: SHELL_OPERATOR_AGENT_TERMINAL_CONTRACT");
}
if (!lib.includes("fn shell_operator_agent_report")) {
  errors.push("lib.rs: shell_operator_agent_report");
}
if (!lib.includes("fn shell_export_operator_agent_report")) {
  errors.push("lib.rs: shell_export_operator_agent_report");
}
if (!boot.includes("shell_operator_agent_report")) {
  errors.push("shell-fluidity-diag-boot.js: agent pane invoke");
}
if (!fluidityPage.includes('id: "agent"')) {
  errors.push("chrome-fluidity-page.js: agent tab");
}
if (
  !fluidityHtml.includes(
    'data-chrome-fluidity-agent-contract="shell-operator-agent-terminal-v1"',
  )
) {
  errors.push("fluidity.html: agent terminal contract marker");
}
if (!trFtl.includes("chrome-fluidity-tab-agent")) {
  errors.push("tr.ftl: agent terminal tab label");
}
if (!trFtl.includes("chrome-fluidity-guide-step-4")) {
  errors.push("tr.ftl: fluidity field guide step 4");
}
if (!trFtl.includes("chrome-fluidity-callout-measure-title")) {
  errors.push("tr.ftl: fluidity measure callout");
}
if (!fluidityPage.includes("chrome-fluidity-guide-step-4")) {
  errors.push("chrome-fluidity-page.js: four-step field guide");
}
if (!fluidityPage.includes("chrome-fluidity-callout-measure-title")) {
  errors.push("chrome-fluidity-page.js: low Hz measure callout");
}

if (errors.length) {
  console.error("verify-shell-fluidity-diag-surface: FAIL");
  for (const e of errors) console.error(`  - ${e}`);
  process.exit(1);
}
console.log("verify-shell-fluidity-diag-surface: ok");
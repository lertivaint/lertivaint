#!/usr/bin/env node
/**
 * B2 — kabuk ürün smoke (E2 + navigation/persist tests).
 */
import { existsSync, readFileSync } from "node:fs";
import { execSync } from "node:child_process";

if (!existsSync("docs/SHELL_UX_100.md")) {
  console.error("verify-b2-shell-e2e: missing docs/SHELL_UX_100.md");
  process.exit(1);
}
if (!existsSync("docs/SHELL_PRODUCT_100.md")) {
  console.error("verify-b2-shell-e2e: missing docs/SHELL_PRODUCT_100.md (S0)");
  process.exit(1);
}

const ux = readFileSync("docs/SHELL_UX_100.md", "utf8");
if (!ux.includes("LERTIVAINT_SHELL_PERSIST=off")) {
  console.error("verify-b2-shell-e2e: document opt-out persist");
  process.exit(1);
}

execSync("node scripts/verify-e2-shell.mjs", { stdio: "inherit" });
execSync("cargo test -p lertiva-shell b2_ --quiet", { stdio: "inherit" });

const lib = readFileSync("crates/lertiva-shell/src/lib.rs", "utf8");
if (!lib.includes("B2: varsayılan açık")) {
  console.error("verify-b2-shell-e2e: default-on persistence required");
  process.exit(1);
}
const persistVersionMatch = lib.match(/PERSIST_VERSION:\s*u32\s*=\s*(\d+)/);
const persistVersion = persistVersionMatch ? Number(persistVersionMatch[1]) : 0;
if (persistVersion < 14) {
  console.error("verify-b2-shell-e2e: shell persist version must be >= 14");
  process.exit(1);
}
for (const needle of [
  "bookmark_bar_status",
  "remove_bookmark",
  "rename_bookmark",
  "s1_bookmark",
  "session_restore_snapshot",
  "ShellPersistFile",
  "navigate_home_active",
  "load_persisted_for_profile",
  "persist_path_for_profile",
  "s2_session",
  "find_in_page_status",
  "apply_active_find_from_renderer",
  "s3_find",
  "adjust_active_zoom",
  "s4_shell",
  "s4_renderer",
  "create_tab_group",
  "tab_groups_status",
  "s5_tab_group",
  "download_shelf_status",
  "queue_download",
  "s6_download",
  "omnibox_suggestions",
  "s7_omnibox",
  "toggle_pin_tab",
  "reorder_tab",
  "s8_",
]) {
  if (!lib.includes(needle)) {
    console.error(`verify-b2-shell-e2e: shell product missing ${needle}`);
    process.exit(1);
  }
}
if (lib.includes("find_in_page_stub")) {
  console.error("verify-b2-shell-e2e: find_in_page_stub forbidden (S3)");
  process.exit(1);
}
if (lib.includes("bookmark_bar_stub_status")) {
  console.error("verify-b2-shell-e2e: stub bookmark bar forbidden (S1)");
  process.exit(1);
}
if (lib.includes("active_tab_group_stub") || lib.includes("tab_group_stub")) {
  console.error("verify-b2-shell-e2e: tab group stub forbidden (S5)");
  process.exit(1);
}
if (lib.includes("download_shelf_stub") || lib.includes("push_download_stub")) {
  console.error("verify-b2-shell-e2e: download stub forbidden (S6)");
  process.exit(1);
}
if (lib.includes("omnibox_suggest_stub") || lib.includes("omnibox_history_stub")) {
  console.error("verify-b2-shell-e2e: omnibox stub forbidden (S7)");
  process.exit(1);
}
if (lib.includes("tab_pin_stub") || lib.includes("tab_drag_stub")) {
  console.error("verify-b2-shell-e2e: tab pin/drag stub forbidden (S8)");
  process.exit(1);
}
if (lib.includes("browsing_history_stub") || lib.includes("site_permission_stub")) {
  console.error("verify-b2-shell-e2e: history/permission stub forbidden (S14)");
  process.exit(1);
}
if (lib.includes("bookmark_folder_stub")) {
  console.error("verify-b2-shell-e2e: bookmark folder stub forbidden (S13)");
  process.exit(1);
}
if (lib.includes("closed_tab_reopen_stub")) {
  console.error("verify-b2-shell-e2e: closed tab stub forbidden (S12)");
  process.exit(1);
}
const tauri = readFileSync("apps/explorer-desktop/src-tauri/src/lib.rs", "utf8");
for (const cmd of [
  "shell_remove_bookmark",
  "shell_rename_bookmark",
  "shell_session_restore_snapshot",
  "shell_find_in_page",
  "shell_find_close",
  "shell_set_zoom",
  "shell_zoom_adjust",
  "shell_zoom_reset",
  "shell_create_tab_group",
  "shell_ungroup_active_tab",
  "shell_toggle_tab_group_collapsed",
  "shell_rename_tab_group",
  "shell_download_active_tab",
  "shell_download_shelf_parity_status",
  "shell_cancel_download",
  "shell_remove_download",
  "shell_omnibox_suggestions",
  "shell_toggle_pin_tab",
  "shell_reorder_tab",
  "shell_reopen_closed_tab",
  "shell_create_bookmark_folder",
  "shell_bookmark_folder_children",
  "shell_bookmark_dnd_parity_status",
  "shell_reorder_bookmark_bar",
  "shell_move_bookmark_to_folder",
  "shell_open_bookmark_by_id",
  "shell_browsing_history",
  "shell_clear_browsing_history",
  "shell_remove_browsing_history",
  "shell_site_permissions_panel",
  "shell_set_site_permission",
  "shell_update_settings",
  "shell_profiles_status",
  "shell_switch_profile",
  "shell_create_profile",
]) {
  if (!tauri.includes(cmd)) {
    console.error(`verify-b2-shell-e2e: missing Tauri ${cmd}`);
    process.exit(1);
  }
}
execSync("cargo test -p lertiva-shell s1_bookmark --quiet", { stdio: "inherit" });
execSync("cargo test -p lertiva-shell s2_ --quiet", { stdio: "inherit" });
execSync("cargo test -p lertiva-shell s3_ --quiet", { stdio: "inherit" });
execSync("cargo test -p lertiva-bridge s3_ --quiet", { stdio: "inherit" });
execSync("cargo test -p lertiva-renderer s3_ --quiet", { stdio: "inherit" });
execSync("cargo test -p lertiva-renderer s4_ --quiet", { stdio: "inherit" });
execSync("cargo test -p lertiva-bridge s4_ --quiet", { stdio: "inherit" });
execSync("cargo test -p lertiva-shell s4_ --quiet", { stdio: "inherit" });
execSync("cargo test -p lertiva-shell s5_ --quiet", { stdio: "inherit" });
execSync("cargo test -p lertiva-shell s6_ --quiet", { stdio: "inherit" });
execSync("cargo test -p lertiva-shell s7_ --quiet", { stdio: "inherit" });
execSync("cargo test -p lertiva-shell s8_ --quiet", { stdio: "inherit" });
execSync("cargo test -p lertiva-shell s9_ --quiet", { stdio: "inherit" });
execSync("cargo test -p lertiva-shell s12_ --quiet", { stdio: "inherit" });
execSync("cargo test -p lertiva-shell s13_ --quiet", { stdio: "inherit" });
execSync("cargo test -p lertiva-shell s14_ --quiet", { stdio: "inherit" });
execSync("cargo test -p lertiva-shell s16_ --quiet", { stdio: "inherit" });
execSync("cargo test -p lertiva-shell s17_ --quiet", { stdio: "inherit" });
execSync("cargo test -p lertiva-shell s18_ --quiet", { stdio: "inherit" });
execSync("cargo test -p lertiva-shell s19_ --quiet -- --test-threads=1", {
  stdio: "inherit",
});

const ipc = readFileSync("crates/lertiva-core/src/lib.rs", "utf8");
for (const needle of ["FindInPage", "FindInPageResult", "SetZoomLevel", "ZoomLevelAck"]) {
  if (!ipc.includes(needle)) {
    console.error(`verify-b2-shell-e2e: S3 IPC missing ${needle}`);
    process.exit(1);
  }
}

execSync("node scripts/run-shell-keyboard-tour.mjs", { stdio: "inherit" });

if (!readFileSync("e2e/shell-keyboard-tour.spec.mjs", "utf8").includes("S9 B2.1")) {
  console.error("verify-b2-shell-e2e: missing S9 Playwright tour");
  process.exit(1);
}

const shellChrome = readFileSync("apps/explorer-desktop/ui/shell-chrome.js", "utf8");
if (
  !shellChrome.includes("shellChromeSettingsReady") ||
  !shellChrome.includes("resolvedChromeShellSettings")
) {
  console.error("verify-b2-shell-e2e: keyboard shortcut settings gate missing");
  process.exit(1);
}

execSync("node scripts/verify-shell-product-s10.mjs", { stdio: "inherit" });
execSync("node scripts/verify-shell-chrome-p0.mjs", { stdio: "inherit" });
execSync("node scripts/verify-shell-chrome-p1-s16.mjs", { stdio: "inherit" });
execSync("node scripts/verify-shell-chrome-p1-s17.mjs", { stdio: "inherit" });
execSync("node scripts/verify-shell-chrome-p1-s18.mjs", { stdio: "inherit" });
execSync("node scripts/verify-shell-chrome-p1-s19.mjs", { stdio: "inherit" });
execSync("cargo test -p lertiva-shell s21_ --quiet", { stdio: "inherit" });
execSync("node scripts/verify-shell-chrome-p2-s21.mjs", { stdio: "inherit" });
execSync("cargo test -p lertiva-shell s22_ --quiet", { stdio: "inherit" });
execSync("node scripts/verify-shell-chrome-p2-s22.mjs", { stdio: "inherit" });
execSync("node scripts/verify-shell-chrome-p2-s23.mjs", { stdio: "inherit" });
execSync("node scripts/verify-shell-chrome-p2-s24.mjs", { stdio: "inherit" });
execSync("node scripts/verify-shell-chrome-p2-s25.mjs", { stdio: "inherit" });
execSync("node scripts/verify-shell-chrome-p2-s26.mjs", { stdio: "inherit" });
execSync("node scripts/verify-shell-chrome-p2-s27.mjs", { stdio: "inherit" });
execSync("node scripts/verify-shell-chrome-p3-s28.mjs", { stdio: "inherit" });
execSync("node scripts/verify-shell-chrome-p3-s29.mjs", { stdio: "inherit" });
execSync("node scripts/verify-shell-chrome-p3-s30.mjs", { stdio: "inherit" });
execSync("node scripts/verify-shell-chrome-p3-s31.mjs", { stdio: "inherit" });
execSync("node scripts/verify-shell-chrome-p3-s32.mjs", { stdio: "inherit" });
execSync("node scripts/verify-shell-chrome-p3-s33.mjs", { stdio: "inherit" });
execSync("node scripts/verify-shell-chrome-p3-s34.mjs", { stdio: "inherit" });
execSync("node scripts/verify-shell-chrome-p3-s35.mjs", { stdio: "inherit" });
execSync("node scripts/verify-shell-chrome-p3-s36.mjs", { stdio: "inherit" });
execSync("node scripts/verify-shell-chrome-p4-s37.mjs", { stdio: "inherit" });
execSync("node scripts/verify-shell-chrome-p4-s38.mjs", { stdio: "inherit" });
execSync("node scripts/verify-shell-chrome-p4-s39.mjs", { stdio: "inherit" });
execSync("node scripts/verify-shell-chrome-p4-s40.mjs", { stdio: "inherit" });
execSync("node scripts/verify-shell-chrome-p4-s41.mjs", { stdio: "inherit" });
execSync("node scripts/verify-shell-chrome-p4-s42.mjs", { stdio: "inherit" });
execSync("node scripts/verify-shell-chrome-p5-s43.mjs", { stdio: "inherit" });
execSync("node scripts/verify-shell-chrome-p5-s44.mjs", { stdio: "inherit" });
execSync("node scripts/verify-shell-chrome-p5-s45.mjs", { stdio: "inherit" });
execSync("node scripts/verify-shell-chrome-p5-s46.mjs", { stdio: "inherit" });
execSync("node scripts/verify-shell-chrome-p5-s47.mjs", { stdio: "inherit" });
execSync("node scripts/verify-shell-chrome-p5-s48.mjs", { stdio: "inherit" });
execSync("node scripts/verify-shell-chrome-p5-s49.mjs", { stdio: "inherit" });
execSync("node scripts/verify-shell-chrome-p5-s50.mjs", { stdio: "inherit" });
execSync("node scripts/verify-shell-chrome-p5-s51.mjs", { stdio: "inherit" });
execSync("node scripts/verify-shell-chrome-p6-s52.mjs", { stdio: "inherit" });
execSync("node scripts/verify-shell-chrome-p6-s53.mjs", { stdio: "inherit" });
execSync("node scripts/verify-shell-chrome-p6-s54.mjs", { stdio: "inherit" });
execSync("node scripts/verify-shell-chrome-p6-s55.mjs", { stdio: "inherit" });
execSync("node scripts/verify-shell-chrome-p7-s56.mjs", { stdio: "inherit" });
execSync("node scripts/verify-shell-chrome-p7-s57.mjs", { stdio: "inherit" });
execSync("node scripts/verify-shell-chrome-p7-s58.mjs", { stdio: "inherit" });
execSync("node scripts/verify-shell-chrome-p7-s59.mjs", { stdio: "inherit" });
execSync("node scripts/verify-shell-chrome-p7-s60.mjs", { stdio: "inherit" });
execSync("node scripts/verify-shell-chrome-p7-s61.mjs", { stdio: "inherit" });
execSync("node scripts/verify-shell-chrome-p7-s62.mjs", { stdio: "inherit" });
execSync("node scripts/verify-shell-chrome-p7-s63.mjs", { stdio: "inherit" });
execSync("node scripts/verify-shell-chrome-p7-s64.mjs", { stdio: "inherit" });
execSync("node scripts/verify-shell-chrome-p7-s65.mjs", { stdio: "inherit" });
execSync("node scripts/verify-shell-chrome-p7-s66.mjs", { stdio: "inherit" });
execSync("node scripts/verify-shell-chrome-p7-s67.mjs", { stdio: "inherit" });
execSync("node scripts/verify-shell-chrome-p7-s68.mjs", { stdio: "inherit" });
execSync("node scripts/verify-shell-chrome-p7-s69.mjs", { stdio: "inherit" });
execSync("node scripts/verify-shell-chrome-p8-s70.mjs", { stdio: "inherit" });
execSync("node scripts/verify-shell-chrome-p8-s71.mjs", { stdio: "inherit" });
execSync("node scripts/verify-shell-chrome-p8-s72.mjs", { stdio: "inherit" });
execSync("node scripts/verify-shell-chrome-p8-s73.mjs", { stdio: "inherit" });
execSync("node scripts/verify-shell-chrome-p8-s74.mjs", { stdio: "inherit" });
execSync("node scripts/verify-shell-chrome-p8-s75.mjs", { stdio: "inherit" });
execSync("node scripts/verify-shell-chrome-p9-s76.mjs", { stdio: "inherit" });
execSync("node scripts/verify-shell-chrome-p9-s77.mjs", { stdio: "inherit" });
execSync("node scripts/verify-shell-chrome-p9-s78.mjs", { stdio: "inherit" });
execSync("node scripts/verify-shell-chrome-p9-s79.mjs", { stdio: "inherit" });
execSync("node scripts/verify-shell-chrome-p9-s80.mjs", { stdio: "inherit" });
execSync("node scripts/verify-shell-chrome-p9-s81.mjs", { stdio: "inherit" });
execSync("node scripts/verify-shell-chrome-p10-s82.mjs", { stdio: "inherit" });
execSync("node scripts/verify-shell-chrome-p10-s83.mjs", { stdio: "inherit" });
execSync("node scripts/verify-shell-chrome-p10-s84.mjs", { stdio: "inherit" });
execSync("node scripts/verify-shell-chrome-p10-s85.mjs", { stdio: "inherit" });
execSync("node scripts/verify-shell-chrome-p10-s86.mjs", { stdio: "inherit" });
execSync("node scripts/verify-shell-chrome-p11-s87.mjs", { stdio: "inherit" });
execSync("node scripts/verify-shell-chrome-p11-s88.mjs", { stdio: "inherit" });
execSync("node scripts/verify-shell-chrome-p11-s89.mjs", { stdio: "inherit" });
execSync("node scripts/verify-shell-chrome-p11-s90.mjs", { stdio: "inherit" });
execSync("node scripts/verify-shell-chrome-p12-s91.mjs", { stdio: "inherit" });
execSync("node scripts/verify-shell-chrome-p12-s92.mjs", { stdio: "inherit" });
execSync("node scripts/verify-shell-chrome-p12-s93.mjs", { stdio: "inherit" });
execSync("node scripts/verify-shell-chrome-p13-s94.mjs", { stdio: "inherit" });
execSync("node scripts/verify-shell-chrome-p13-s95.mjs", { stdio: "inherit" });
execSync("node scripts/verify-shell-chrome-p13-s96.mjs", { stdio: "inherit" });
execSync("node scripts/verify-shell-chrome-p14-s97.mjs", { stdio: "inherit" });
execSync("node scripts/verify-shell-chrome-p14-s98.mjs", { stdio: "inherit" });
execSync("node scripts/verify-shell-chrome-p14-s99.mjs", { stdio: "inherit" });
execSync("node scripts/verify-shell-chrome-p15-s100.mjs", { stdio: "inherit" });
execSync("node scripts/verify-shell-chrome-p15-s101.mjs", { stdio: "inherit" });
execSync("node scripts/verify-shell-chrome-p15-s102.mjs", { stdio: "inherit" });
execSync("node scripts/verify-shell-chrome-p16-s103.mjs", { stdio: "inherit" });
execSync("node scripts/verify-shell-chrome-p16-s104.mjs", { stdio: "inherit" });
execSync("node scripts/verify-shell-chrome-p16-s105.mjs", { stdio: "inherit" });
execSync("node scripts/verify-shell-chrome-p17-s106.mjs", { stdio: "inherit" });
execSync("node scripts/verify-shell-chrome-p17-s107.mjs", { stdio: "inherit" });
execSync("node scripts/verify-shell-chrome-p17-s108.mjs", { stdio: "inherit" });
execSync("node scripts/verify-shell-chrome-p18-s109.mjs", { stdio: "inherit" });
execSync("node scripts/verify-shell-chrome-p18-s110.mjs", { stdio: "inherit" });
execSync("node scripts/verify-shell-chrome-p18-s111.mjs", { stdio: "inherit" });
execSync("node scripts/verify-shell-chrome-p19-s112.mjs", { stdio: "inherit" });
execSync("node scripts/verify-shell-chrome-p19-s113.mjs", { stdio: "inherit" });
execSync("node scripts/verify-shell-chrome-p19-s114.mjs", { stdio: "inherit" });
execSync("node scripts/verify-shell-chrome-p20-s115.mjs", { stdio: "inherit" });
execSync("node scripts/verify-shell-chrome-p20-s116.mjs", { stdio: "inherit" });
execSync("node scripts/verify-shell-chrome-p20-s117.mjs", { stdio: "inherit" });
execSync("node scripts/verify-shell-chrome-p21-s118.mjs", { stdio: "inherit" });
execSync("node scripts/verify-shell-chrome-p21-s119.mjs", { stdio: "inherit" });
execSync("node scripts/verify-shell-chrome-p21-s120.mjs", { stdio: "inherit" });
execSync("node scripts/verify-shell-chrome-p22-s121.mjs", { stdio: "inherit" });
execSync("node scripts/verify-shell-chrome-p22-s122.mjs", { stdio: "inherit" });
execSync("node scripts/verify-shell-chrome-p22-s123.mjs", { stdio: "inherit" });
execSync("node scripts/verify-shell-chrome-p23-s124.mjs", { stdio: "inherit" });
execSync("node scripts/verify-shell-chrome-p23-s125.mjs", { stdio: "inherit" });
execSync("node scripts/verify-shell-chrome-p23-s126.mjs", { stdio: "inherit" });

console.log("verify-b2-shell-e2e: ok");

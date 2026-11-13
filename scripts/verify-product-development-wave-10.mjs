#!/usr/bin/env node
/**
 * Ürün derinleştirme wave 10 — UD7.1–UD7.3.
 */
import { existsSync, readFileSync } from "node:fs";
import { execSync } from "node:child_process";

const shell = readFileSync("crates/lertiva-shell/src/lib.rs", "utf8");
const ux = readFileSync("docs/SHELL_UX_100.md", "utf8");
const ext = readFileSync("crates/lertiva-extensions/src/lib.rs", "utf8");
const desktop = readFileSync("apps/explorer-desktop/src-tauri/src/lib.rs", "utf8");
const mainJs = readFileSync("apps/explorer-desktop/ui/main.js", "utf8");
const html = readFileSync("apps/explorer-desktop/ui/index.html", "utf8");

if (!shell.includes("APPDATA") || !shell.includes("Application Support")) {
  console.error("verify-product-development-wave-10: cross-platform persist paths");
  process.exit(1);
}
if (!ux.includes("%APPDATA%")) {
  console.error("verify-product-development-wave-10: SHELL_UX_100 windows path");
  process.exit(1);
}

if (!ext.includes("extension_runtime_host_status")) {
  console.error("verify-product-development-wave-10: runtime host API");
  process.exit(1);
}
if (
  !desktop.includes("extension_runtime_host_status") ||
  !mainJs.includes("extension_runtime_host_status") ||
  !html.includes("extensions-runtime-host")
) {
  console.error("verify-product-development-wave-10: UI/runtime host wire");
  process.exit(1);
}

execSync("cargo test -p lertiva-shell b2_persist_path_platform_default --quiet", {
  stdio: "inherit",
});
execSync("node scripts/verify-b2-shell-e2e.mjs", { stdio: "inherit" });
execSync("cargo test -p lertiva-extensions ud72_runtime_host_after_sideload_ack --quiet", {
  stdio: "inherit",
});
execSync("node scripts/verify-b10-extensions-mvp.mjs", { stdio: "inherit" });

const devtools = readFileSync("crates/lertiva-core/src/devtools.rs", "utf8");
if (!devtools.includes("set_user_devtools_port")) {
  console.error("verify-product-development-wave-10: UD7.3 port API");
  process.exit(1);
}
if (!desktop.includes("set_user_devtools_port")) {
  console.error("verify-product-development-wave-10: UD7.3 Tauri port wire");
  process.exit(1);
}
if (
  !html.includes("devtools-port-row") ||
  !mainJs.includes("syncOptInUi") ||
  !mainJs.includes("port,")
) {
  console.error("verify-product-development-wave-10: UD7.3 devtools UX");
  process.exit(1);
}
execSync("cargo test -p lertiva-core ud73_ -q", { stdio: "inherit" });
execSync("node scripts/verify-b11-devtools-smoke.mjs", { stdio: "inherit" });

const sync = readFileSync("crates/lertiva-sync/src/lib.rs", "utf8");
if (!sync.includes("auth_stub_ui_visible") || !html.includes("sync-local-first-line")) {
  console.error("verify-product-development-wave-10: UD7.4 local-first UX");
  process.exit(1);
}
if (!mainJs.includes("sync-local-first-line") || !mainJs.includes("ui_visible")) {
  console.error("verify-product-development-wave-10: UD7.4 panel wire");
  process.exit(1);
}
execSync("cargo test -p lertiva-sync ud74_ -q", { stdio: "inherit" });

if (!mainJs.includes("syncCloudOptInUi")) {
  console.error("verify-product-development-wave-10: UD7.4 cloud opt-in UX");
  process.exit(1);
}
if (!mainJs.includes("extensionsAckOptInUi")) {
  console.error("verify-product-development-wave-10: UD7.2 extensions ack gate");
  process.exit(1);
}
if (!mainJs.includes("pwaAckOptInUi") || !mainJs.includes("lertivaint-sync-profile-id")) {
  console.error("verify-product-development-wave-10: UD7.7 PWA/profile UX");
  process.exit(1);
}
if (!existsSync("scripts/verify-product-main-pf16.mjs")) {
  console.error("verify-product-development-wave-10: UD7.8 PF16 script");
  process.exit(1);
}

const tauriConf = readFileSync("apps/explorer-desktop/src-tauri/tauri.conf.json", "utf8");
if (!tauriConf.includes('"active": true') || !tauriConf.includes("appimage")) {
  console.error("verify-product-development-wave-10: UD7.5 bundle config");
  process.exit(1);
}
const releaseYml = readFileSync(".github/workflows/release.yml", "utf8");
if (!releaseYml.includes("TAURI_BUNDLES: appimage")) {
  console.error("verify-product-development-wave-10: UD7.5 linux release bundle");
  process.exit(1);
}
execSync("node scripts/verify-tauri-bundle-config.mjs", { stdio: "inherit" });

console.log("verify-product-development-wave-10: ok (UD7 tamam)");

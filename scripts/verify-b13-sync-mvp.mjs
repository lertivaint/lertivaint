#!/usr/bin/env node
/**
 * B13 — Sync/PWA MVP: export/import, offline shell, PWA UI, auth ADR.
 */
import { existsSync, readFileSync } from "node:fs";
import { execSync } from "node:child_process";

for (const p of [
  "docs/SYNC_PRODUCT_B13.md",
  "docs/adr/468-b13-auth-sso-stub.md",
  "apps/explorer-desktop/ui/offline.html",
  "apps/explorer-desktop/ui/service-worker.js",
  "crates/lertiva-sync/src/lib.rs",
]) {
  if (!existsSync(p)) {
    console.error(`verify-b13-sync-mvp: missing ${p}`);
    process.exit(1);
  }
}

const sw = readFileSync("apps/explorer-desktop/ui/service-worker.js", "utf8");
if (!sw.includes("offline.html")) {
  console.error("verify-b13-sync-mvp: service worker must cache offline.html");
  process.exit(1);
}

const html = readFileSync("apps/explorer-desktop/ui/index.html", "utf8");
for (const id of ["pwa-sync-panel", "pwa-install", "reading-export", "reading-import"]) {
  if (!html.includes(id)) {
    console.error(`verify-b13-sync-mvp: index.html missing #${id}`);
    process.exit(1);
  }
}

const mainJs = readFileSync("apps/explorer-desktop/ui/main.js", "utf8");
for (const needle of [
  "initPwaSyncSettings",
  "reading_list_export",
  "reading_list_import",
  "pwaAckOptInUi",
  "lertivaint-sync-profile-id",
]) {
  if (!mainJs.includes(needle)) {
    console.error(`verify-b13-sync-mvp: main.js missing ${needle}`);
    process.exit(1);
  }
}

const desktop = readFileSync("apps/explorer-desktop/src-tauri/src/lib.rs", "utf8");
for (const needle of ["reading_list_export", "auth_stub_status", "simulate_two_profile"]) {
  if (needle === "simulate_two_profile" && !readFileSync("crates/lertiva-sync/src/lib.rs", "utf8").includes(needle)) {
    console.error(`verify-b13-sync-mvp: sync crate missing ${needle}`);
    process.exit(1);
  }
  if (needle !== "simulate_two_profile" && !desktop.includes(needle)) {
    console.error(`verify-b13-sync-mvp: Tauri missing ${needle}`);
    process.exit(1);
  }
}

execSync("bash scripts/run-sync-pwa-product-smoke.sh", { stdio: "inherit" });
execSync("node scripts/verify-e13-sync-pwa.mjs", { stdio: "inherit" });

console.log("verify-b13-sync-mvp: ok");

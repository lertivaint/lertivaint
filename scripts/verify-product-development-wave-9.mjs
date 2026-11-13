#!/usr/bin/env node
/**
 * Ürün UD6.1 + UD6.2 + UD6.3 + UD0 stretch (wave 9).
 */
import { existsSync, readFileSync } from "node:fs";
import { execSync } from "node:child_process";

const html = readFileSync("apps/explorer-desktop/ui/index.html", "utf8");
const mainJs = readFileSync("apps/explorer-desktop/ui/main.js", "utf8");
const desktop = readFileSync("apps/explorer-desktop/src-tauri/src/lib.rs", "utf8");
const ext = readFileSync("crates/lertiva-extensions/src/lib.rs", "utf8");
const sync = readFileSync("crates/lertiva-sync/src/lib.rs", "utf8");

for (const needle of [
  "extensions-panel",
  "mobile-panel",
  "sync-cloud-apply",
  "set_extensions_sideload_ack",
  "set_user_cloud_sync",
]) {
  const hay = needle.includes("set_") ? desktop : needle.includes("-panel") ? html : mainJs;
  if (!hay.includes(needle)) {
    console.error(`verify-product-development-wave-9: missing ${needle}`);
    process.exit(1);
  }
}

if (
  !mainJs.includes("initExtensionsV2Panel") ||
  !mainJs.includes("initMobileV2Panel") ||
  !mainJs.includes("set_user_pwa_opt_in")
) {
  console.error("verify-product-development-wave-9: v2 UI init");
  process.exit(1);
}

if (!ext.includes("set_sideload_acknowledged") || !sync.includes("set_user_cloud_sync")) {
  console.error("verify-product-development-wave-9: UD6 crate APIs");
  process.exit(1);
}

if (!existsSync("docs/STRETCH_STATUS.md")) {
  console.error("verify-product-development-wave-9: STRETCH_STATUS");
  process.exit(1);
}
const stretch = readFileSync("docs/STRETCH_STATUS.md", "utf8");
if (!/durduruldu|donduruldu|frozen|kapal/i.test(stretch)) {
  console.error("verify-product-development-wave-9: stretch must be frozen");
  process.exit(1);
}

execSync("cargo test -p lertiva-extensions ud61_sideload_ack_toggles_env", {
  stdio: "inherit",
});
execSync("cargo test -p lertiva-sync ud63_cloud_sync_opt_in_requires_ack", {
  stdio: "inherit",
});

console.log("verify-product-development-wave-9: ok (UD6.1 + UD6.2 + UD6.3)");

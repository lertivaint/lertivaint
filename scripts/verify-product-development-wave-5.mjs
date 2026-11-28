#!/usr/bin/env node
/**
 * Ürün UD3.2 + UD2.4 + UD1.6 (wave 5).
 */
import { existsSync, readFileSync } from "node:fs";
import { execSync } from "node:child_process";

const stage = readFileSync("scripts/stage-macos-cef-for-bundle.sh", "utf8");
const bundleRs = readFileSync("crates/lertiva-bridge/src/macos_cef_bundle.rs", "utf8");
const tauri = readFileSync("apps/explorer-desktop/src-tauri/tauri.conf.json", "utf8");
const desktop = readFileSync("apps/explorer-desktop/src-tauri/src/lib.rs", "utf8");
const mainJs = readFileSync("apps/explorer-desktop/ui/main.js", "utf8");

if (
  !stage.includes("write-cef-bundle-manifest.mjs") ||
  !stage.includes("MANIFEST_ARCH=arm64")
) {
  console.error("verify-product-development-wave-5: CEF stage manifest");
  process.exit(1);
}
if (!bundleRs.includes("apply_macos_cef_bundle_env_if_unset")) {
  console.error("verify-product-development-wave-5: bundle env apply");
  process.exit(1);
}
if (
  !tauri.includes("macos-beta-cef-resources") ||
  !tauri.includes("cef-bundle-manifest.json")
) {
  console.error("verify-product-development-wave-5: tauri CEF manifest embed");
  process.exit(1);
}
if (!existsSync("testdata/cef/macos-beta-sites.json")) {
  console.error("verify-product-development-wave-5: macos-beta-sites.json");
  process.exit(1);
}
if (!desktop.includes("fn macos_beta_sites") || !desktop.includes("fn macos_osr_r3_status")) {
  console.error("verify-product-development-wave-5: tauri beta/macos commands");
  process.exit(1);
}
if (!mainJs.includes("macos_osr_r3_status")) {
  console.error("verify-product-development-wave-5: UI macOS OSR hint");
  process.exit(1);
}

execSync("bash scripts/stage-macos-cef-for-bundle.sh", { stdio: "inherit" });
if (!existsSync("dist/macos-beta-cef-resources/cef-bundle-manifest.json")) {
  console.error("verify-product-development-wave-5: manifest not written");
  process.exit(1);
}

execSync("cargo test -p lertiva-bridge ud32_manifest_contract_fields", {
  stdio: "inherit",
});
execSync("cargo test -p lertiva-shell ud24_macos_beta_sites_fixture", {
  stdio: "inherit",
});

console.log("verify-product-development-wave-5: ok (UD3.2 + UD2.4 + UD1.6)");

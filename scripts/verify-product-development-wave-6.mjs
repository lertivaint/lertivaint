#!/usr/bin/env node
/**
 * Ürün UD3.3 + UD4.1 (wave 6).
 */
import { existsSync, readFileSync } from "node:fs";
import { execSync } from "node:child_process";

const stage = readFileSync("scripts/stage-macos-cef-for-bundle.sh", "utf8");
const bundleRs = readFileSync("crates/lertiva-bridge/src/macos_cef_bundle.rs", "utf8");
const host = readFileSync("crates/lertiva-bridge/src/host.rs", "utf8");
const macosRs = readFileSync("crates/lertiva-core/src/osr_macos.rs", "utf8");
const gpu = readFileSync("crates/lertiva-osr-gpu/src/macos_product.rs", "utf8");
const desktop = readFileSync("apps/explorer-desktop/src-tauri/src/lib.rs", "utf8");
const mainJs = readFileSync("apps/explorer-desktop/ui/main.js", "utf8");

if (
  !stage.includes("write-cef-bundle-manifest.mjs") ||
  !stage.includes("LERTIVAINT_CEF_MANIFEST_EMBEDDED") ||
  !stage.includes("explorer-renderer")
) {
  console.error("verify-product-development-wave-6: stage UD4.1 fields");
  process.exit(1);
}
if (!bundleRs.includes("cef_framework_embedded") || !bundleRs.includes("LERTIVAINT_CEF_EMBEDDED_IN_APP")) {
  console.error("verify-product-development-wave-6: bundle embed env");
  process.exit(1);
}
if (!host.includes("macos_cef_bundle::resolve_macos_cef_bundle_root")) {
  console.error("verify-product-development-wave-6: bundled renderer resolve");
  process.exit(1);
}
if (!macosRs.includes("apply_macos_metal_product_env_if_unset")) {
  console.error("verify-product-development-wave-6: macOS metal product env");
  process.exit(1);
}
if (!gpu.includes("stage_macos_metal_product_from_bgra")) {
  console.error("verify-product-development-wave-6: macos_product module");
  process.exit(1);
}
if (!desktop.includes("stage_osr_macos_metal_product")) {
  console.error("verify-product-development-wave-6: tauri metal product command");
  process.exit(1);
}
if (!mainJs.includes("stage_osr_macos_metal_product")) {
  console.error("verify-product-development-wave-6: UI metal product path");
  process.exit(1);
}

execSync("bash scripts/stage-macos-cef-for-bundle.sh", { stdio: "inherit" });
const manifestPath = "dist/macos-beta-cef-resources/cef-bundle-manifest.json";
if (!existsSync(manifestPath)) {
  console.error("verify-product-development-wave-6: missing manifest");
  process.exit(1);
}
const manifest = JSON.parse(readFileSync(manifestPath, "utf8"));
if (manifest.schema !== "lertivaint/macos-cef-bundle/1") {
  console.error("verify-product-development-wave-6: manifest schema");
  process.exit(1);
}

execSync("cargo test -p lertiva-osr-gpu ud33_non_macos_reports_not_applicable_path", {
  stdio: "inherit",
});
execSync("cargo test -p lertiva-bridge ud32_manifest_contract_fields", {
  stdio: "inherit",
});

console.log("verify-product-development-wave-6: ok (UD3.3 + UD4.1)");

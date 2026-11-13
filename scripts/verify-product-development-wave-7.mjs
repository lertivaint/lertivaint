#!/usr/bin/env node
/**
 * Ürün UD4.2 + UD4.3 + UD5.1 (wave 7).
 */
import { existsSync, readFileSync } from "node:fs";
import { execSync } from "node:child_process";

const conf = JSON.parse(
  readFileSync("apps/explorer-desktop/src-tauri/tauri.conf.json", "utf8"),
);
const fileText = readFileSync("apps/explorer-desktop/updater.pubkey", "utf8").replace(
  /\r\n/g,
  "\n",
);
const normalized = fileText.endsWith("\n") ? fileText : `${fileText}\n`;
const fromConf = Buffer.from(conf.plugins.updater.pubkey, "base64").toString("utf8");
if (fromConf !== normalized) {
  console.error("verify-product-development-wave-7: updater pubkey drift (run sync-tauri-updater-pubkey.mjs)");
  process.exit(1);
}

const lib = readFileSync("apps/explorer-desktop/src-tauri/src/lib.rs", "utf8");
if (!lib.includes("repo_pubkey_path") || !lib.includes("updater_pubkey_synced")) {
  console.error("verify-product-development-wave-7: updater_config UD4.2 fields");
  process.exit(1);
}

execSync("node scripts/verify-updater-config.mjs", { stdio: "inherit" });
execSync("node scripts/verify-macos-desktop-beta-dbeta6.mjs", { stdio: "inherit" });

const signed = readFileSync("docs/SIGNED_RELEASE.md", "utf8");
if (!signed.includes("UD4.3") || !signed.includes("notarize-macos-artifact.sh")) {
  console.error("verify-product-development-wave-7: SIGNED_RELEASE UD4.3");
  process.exit(1);
}

const seatbelt = readFileSync("crates/lertiva-core/src/macos_seatbelt.rs", "utf8");
const rendererEnv = readFileSync("crates/lertiva-bridge/src/renderer_env.rs", "utf8");
const rendererLib = readFileSync("crates/lertiva-renderer/src/lib.rs", "utf8");
if (
  !seatbelt.includes("MACOS_RENDERER_SEATBELT_PROFILE") ||
  !seatbelt.includes("try_apply_macos_renderer_seatbelt")
) {
  console.error("verify-product-development-wave-7: macos_seatbelt module");
  process.exit(1);
}
if (!rendererEnv.includes("LERTIVAINT_MACOS_SEATBELT_RENDERER")) {
  console.error("verify-product-development-wave-7: renderer env seatbelt");
  process.exit(1);
}
if (!rendererLib.includes("try_apply_macos_renderer_seatbelt")) {
  console.error("verify-product-development-wave-7: renderer applies seatbelt");
  process.exit(1);
}
if (!existsSync("docs/macos-renderer-seatbelt.sb")) {
  console.error("verify-product-development-wave-7: missing seatbelt profile");
  process.exit(1);
}

execSync("cargo test -p lertiva-core ud51_seatbelt_profile_contract", {
  stdio: "inherit",
});

console.log("verify-product-development-wave-7: ok (UD4.2 + UD4.3 + UD5.1)");

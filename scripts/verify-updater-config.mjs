#!/usr/bin/env node
import { readFileSync, existsSync } from "node:fs";

const confPath = "apps/explorer-desktop/src-tauri/tauri.conf.json";
const pubkeyPath = "apps/explorer-desktop/updater.pubkey";

for (const p of [confPath, pubkeyPath, "docs/UPDATER.md"]) {
  if (!existsSync(p)) {
    console.error(`[updater] missing ${p}`);
    process.exit(1);
  }
}

const conf = JSON.parse(readFileSync(confPath, "utf8"));
const updater = conf.plugins?.updater;
if (!updater?.pubkey || !Array.isArray(updater.endpoints) || !updater.endpoints.length) {
  console.error("[updater] tauri.conf plugins.updater incomplete");
  process.exit(1);
}

if (!conf.plugins.updater.endpoints[0].includes("updater.json")) {
  console.error("[updater] expected updater.json endpoint");
  process.exit(1);
}

const lib = readFileSync("apps/explorer-desktop/src-tauri/src/lib.rs", "utf8");
if (!lib.includes("tauri_plugin_updater") || !lib.includes("check_for_update")) {
  console.error("[updater] lib.rs missing plugin or commands");
  process.exit(1);
}

const fileText = readFileSync(pubkeyPath, "utf8").replace(/\r\n/g, "\n");
const normalized = fileText.endsWith("\n") ? fileText : `${fileText}\n`;
const fromConf = Buffer.from(updater.pubkey, "base64").toString("utf8");
if (fromConf !== normalized) {
  console.error("[updater] pubkey drift — run: node scripts/sync-tauri-updater-pubkey.mjs");
  process.exit(1);
}

if (!existsSync("scripts/sync-tauri-updater-pubkey.mjs")) {
  console.error("[updater] missing sync-tauri-updater-pubkey.mjs");
  process.exit(1);
}

console.log("[updater] config OK (UD4.2 pubkey synced)");

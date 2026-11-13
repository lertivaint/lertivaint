#!/usr/bin/env node
/**
 * UD4.2 — sync apps/explorer-desktop/updater.pubkey → tauri.conf.json plugins.updater.pubkey (base64).
 */
import { readFileSync, writeFileSync } from "node:fs";

const pubkeyPath = "apps/explorer-desktop/updater.pubkey";
const confPath = "apps/explorer-desktop/src-tauri/tauri.conf.json";

const fileText = readFileSync(pubkeyPath, "utf8").replace(/\r\n/g, "\n");
if (!fileText.trim().startsWith("untrusted comment:")) {
  console.error("[sync-updater-pubkey] invalid minisign pubkey file");
  process.exit(1);
}
const normalized = fileText.endsWith("\n") ? fileText : `${fileText}\n`;
const b64 = Buffer.from(normalized, "utf8").toString("base64");

const conf = JSON.parse(readFileSync(confPath, "utf8"));
if (!conf.plugins?.updater) {
  console.error("[sync-updater-pubkey] missing plugins.updater");
  process.exit(1);
}
const prev = conf.plugins.updater.pubkey;
conf.plugins.updater.pubkey = b64;
writeFileSync(confPath, `${JSON.stringify(conf, null, 2)}\n`);
if (prev === b64) {
  console.log("[sync-updater-pubkey] already synced");
} else {
  console.log("[sync-updater-pubkey] updated tauri.conf pubkey from updater.pubkey");
}

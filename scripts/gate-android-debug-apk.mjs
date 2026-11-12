#!/usr/bin/env node
/**
 * B12 — Android debug APK static gate (SDK/NDK optional).
 */
import { existsSync, readFileSync } from "node:fs";

const gatePath = "apps/explorer-mobile/android-debug-apk-gate.json";
if (!existsSync(gatePath)) {
  console.error("gate-android-debug-apk: missing gate manifest");
  process.exit(1);
}

const gate = JSON.parse(readFileSync(gatePath, "utf8"));
for (const key of ["application_id", "build_script", "tauri_app"]) {
  if (!gate[key]) {
    console.error(`gate-android-debug-apk: gate json missing ${key}`);
    process.exit(1);
  }
}

if (!existsSync(gate.build_script)) {
  console.error("gate-android-debug-apk: build_script path missing");
  process.exit(1);
}

const conf = "apps/explorer-desktop/src-tauri/tauri.conf.json";
if (!existsSync(conf)) {
  console.error("gate-android-debug-apk: missing tauri.conf.json");
  process.exit(1);
}
const tauri = JSON.parse(readFileSync(conf, "utf8"));
if (tauri.identifier !== gate.application_id) {
  console.error("gate-android-debug-apk: application_id mismatch");
  process.exit(1);
}

console.log("gate-android-debug-apk: ok (static)");

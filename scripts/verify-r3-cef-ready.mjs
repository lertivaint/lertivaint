#!/usr/bin/env node
/**
 * R3 repo kapısı — scriptler ve dmg gömme; canlı CEF yalnızca Mac'te.
 */
import { existsSync, readFileSync } from "node:fs";

const must = [
  "scripts/download-cef-macos.sh",
  "scripts/mac-r3-cef-pipeline.sh",
  "scripts/mac-r3-deps-check.sh",
  "docs/MAC_R3_CEF_INTEL.md",
];
const errors = [];
for (const p of must) {
  if (!existsSync(p)) errors.push(`missing ${p}`);
}
const dmg = readFileSync("scripts/package-macos-unsigned-dmg.sh", "utf8");
if (!dmg.includes("Contents/Resources/macos-beta-cef-resources")) {
  errors.push("package-macos-unsigned-dmg must embed CEF resources");
}
const boot = readFileSync("crates/lertiva-bridge/src/renderer_env.rs", "utf8");
if (!boot.includes("LERTIVAINT_SHELL_IFRAME_FALLBACK") || !boot.includes('"0"')) {
  errors.push("bootstrap must disable iframe default when CEF staged");
}

if (errors.length) {
  console.error("verify-r3-cef-ready: FAIL");
  for (const e of errors) console.error(`  - ${e}`);
  process.exit(1);
}
console.log("verify-r3-cef-ready: ok (Mac: ./scripts/mac-r3-cef-pipeline.sh)");
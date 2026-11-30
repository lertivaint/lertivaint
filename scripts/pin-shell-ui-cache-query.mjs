#!/usr/bin/env node
/**
 * lib.rs SHELL_UI_MAIN_CACHE_QUERY (+ EXPLORER_SHELL_FIX_WAVE eşitliği) → index.html main.js?v=
 * apply-local-build öncesi çalıştırılır; dalga kayması apply sonrası eski UI’yı engeller.
 */
import fs from "node:fs";
import path from "node:path";
import { fileURLToPath } from "node:url";
import { verifyExplorerShellFixWaveInLib } from "./lib/explorer-shell-fix-wave.mjs";

const root = path.resolve(path.dirname(fileURLToPath(import.meta.url)), "..");
const libPath = path.join(root, "apps/explorer-desktop/src-tauri/src/lib.rs");
const indexPath = path.join(root, "apps/explorer-desktop/ui/index.html");

const lib = fs.readFileSync(libPath, "utf8");
const errors = [];
const wave = verifyExplorerShellFixWaveInLib(lib, errors);
if (errors.length) {
  console.error("pin-shell-ui-cache-query: FAIL");
  for (const e of errors) console.error(`  - ${e}`);
  process.exit(1);
}
if (!wave) {
  console.error("pin-shell-ui-cache-query: EXPLORER_SHELL_FIX_WAVE missing");
  process.exit(1);
}

let html = fs.readFileSync(indexPath, "utf8");
const current = html.match(/main\.js\?v=([^"]+)/)?.[1];
if (current === wave) {
  console.log(`pin-shell-ui-cache-query: ok (main.js?v=${wave})`);
  process.exit(0);
}
const next = html.replace(/main\.js\?v=[^"]+/, `main.js?v=${wave}`);
if (next === html) {
  console.error("pin-shell-ui-cache-query: index.html main.js?v= satırı bulunamadı");
  process.exit(1);
}
fs.writeFileSync(indexPath, next);
console.log(`pin-shell-ui-cache-query: index.html ${current ?? "?"} → ${wave}`);
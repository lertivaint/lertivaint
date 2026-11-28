#!/usr/bin/env node
/** lib.rs SHELL_UI_MAIN_CACHE_QUERY (çok satırlı const) — terminal probe için. */
import { readFileSync, existsSync } from "node:fs";
import { join, resolve, dirname } from "node:path";
import { fileURLToPath } from "node:url";

const root = resolve(dirname(fileURLToPath(import.meta.url)), "..");
const libPath = join(root, "apps/explorer-desktop/src-tauri/src/lib.rs");
const indexPath = join(root, "apps/explorer-desktop/ui/index.html");

let query = "";
if (existsSync(libPath)) {
  const lib = readFileSync(libPath, "utf8");
  const wave = lib.match(/EXPLORER_SHELL_FIX_WAVE:\s*&str\s*=\s*"([^"]+)"/);
  const ui = lib.match(/SHELL_UI_MAIN_CACHE_QUERY:\s*&str\s*=\s*"([^"]+)"/s);
  if (wave) {
    query = wave[1];
  } else if (ui) {
    query = ui[1];
  }
}
if (!query && existsSync(indexPath)) {
  const html = readFileSync(indexPath, "utf8");
  const m2 = html.match(/main\.js\?v=([^"]+)/);
  if (m2) {
    query = m2[1];
  }
}
process.stdout.write(query);
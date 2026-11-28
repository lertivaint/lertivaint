/** Faz 1 — lib.rs EXPLORER_SHELL_FIX_WAVE (saha dalgası); program pin 0.0.128 ayrı. */
import fs from "node:fs";
import path from "node:path";
import { fileURLToPath } from "node:url";

const root = path.resolve(path.dirname(fileURLToPath(import.meta.url)), "../..");

export function explorerShellFixWaveFromLibRs(libRsText) {
  const m = libRsText.match(/EXPLORER_SHELL_FIX_WAVE:\s*&str\s*=\s*"([^"]+)"/);
  return m?.[1] ?? null;
}

export function readExplorerShellFixWave() {
  const libPath = path.join(root, "apps/explorer-desktop/src-tauri/src/lib.rs");
  return explorerShellFixWaveFromLibRs(fs.readFileSync(libPath, "utf8"));
}

/** Canonical check for product verify scripts (replaces hard-coded 0.0.128). */
export function verifyExplorerShellFixWaveInLib(libRsText, errors) {
  const wave = explorerShellFixWaveFromLibRs(libRsText);
  if (!wave) {
    errors.push("lib.rs: EXPLORER_SHELL_FIX_WAVE missing");
    return null;
  }
  const ui = libRsText.match(/SHELL_UI_MAIN_CACHE_QUERY:\s*&str\s*=\s*"([^"]+)"/)?.[1];
  if (ui && ui !== wave) {
    errors.push("lib.rs: SHELL_UI_MAIN_CACHE_QUERY must match EXPLORER_SHELL_FIX_WAVE");
  }
  return wave;
}
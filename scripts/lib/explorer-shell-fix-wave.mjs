/** Faz 1 — lib.rs EXPLORER_SHELL_FIX_WAVE (saha dalgası); program pin 0.0.128 ayrı. */
import fs from "node:fs";
import path from "node:path";
import { fileURLToPath } from "node:url";

const root = path.resolve(path.dirname(fileURLToPath(import.meta.url)), "../..");

function libRsStrConst(libRsText, constName) {
  const name = constName.replace(/[.*+?^${}()|[\]\\]/g, "\\$&");
  const multiline = new RegExp(`${name}:\\s*&str\\s*=\\s*\\n\\s*"([^"]+)"`, "m");
  const single = new RegExp(`${name}:\\s*&str\\s*=\\s*"([^"]+)"`, "m");
  return (libRsText.match(multiline) || libRsText.match(single))?.[1] ?? null;
}

export function explorerShellFixWaveFromLibRs(libRsText) {
  return libRsStrConst(libRsText, "EXPLORER_SHELL_FIX_WAVE");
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
  const ui = libRsStrConst(libRsText, "SHELL_UI_MAIN_CACHE_QUERY");
  if (!ui) {
    errors.push("lib.rs: SHELL_UI_MAIN_CACHE_QUERY missing");
    return wave;
  }
  if (ui !== wave) {
    errors.push(
      `lib.rs: EXPLORER_SHELL_FIX_WAVE must match SHELL_UI_MAIN_CACHE_QUERY (got wave=${wave} ui=${ui})`,
    );
  }
  return wave;
}
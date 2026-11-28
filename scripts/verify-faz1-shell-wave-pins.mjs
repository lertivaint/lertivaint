#!/usr/bin/env node
/** Faz 1 envanter — hangi verify dosyaları hâlâ 0.0.128 program dalgasını sabitliyor. */
import fs from "node:fs";
import path from "node:path";
import { fileURLToPath } from "node:url";
import { readExplorerShellFixWave } from "./lib/explorer-shell-fix-wave.mjs";

const root = path.resolve(path.dirname(fileURLToPath(import.meta.url)), "..");
const PIN = "0.0.128-cpfshellb2programkapanis-program-signoff";
const migrated = new Set([
  "verify-cpf5r4-sdl-release.mjs",
  "verify-cpf5-sandbox-security.mjs",
  "verify-cpf6-web-compat.mjs",
  "verify-cpf4r5-ui.mjs",
  "verify-cpf4r4-profiles.mjs",
  "verify-cpf4r7-program-signoff.mjs",
  "verify-cpf5r3-security-panel.mjs",
]);

const scriptsDir = path.join(root, "scripts");
const pinned = [];
for (const name of fs.readdirSync(scriptsDir)) {
  if (name === "verify-faz1-shell-wave-pins.mjs") continue;
  if (!name.startsWith("verify-") || !name.endsWith(".mjs")) continue;
  const body = fs.readFileSync(path.join(scriptsDir, name), "utf8");
  if (body.includes(PIN) && !migrated.has(name)) {
    pinned.push(name);
  }
}

const live = readExplorerShellFixWave();
console.log(`verify-faz1-shell-wave-pins: live_wave=${live ?? "?"}`);
console.log(`  migrated (dynamic): ${[...migrated].sort().join(", ")}`);
console.log(`  still_pinned (${pinned.length}):`);
for (const n of pinned.sort()) {
  console.log(`    - ${n}`);
}

if (pinned.length) {
  console.log(
    "  not: program-signoff verify’leri tarihsel pin tutabilir; ürün kapıları migrated listede olmalı.",
  );
}
console.log("verify-faz1-shell-wave-pins: ok");
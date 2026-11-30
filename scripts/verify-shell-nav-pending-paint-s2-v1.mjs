#!/usr/bin/env node
/** S2 — navPending ~60Hz pump + aktif LVOS probe hızlı yolu (Chrome algısı, motor→ekran). */
import fs from "node:fs";
import path from "node:path";
import { fileURLToPath } from "node:url";

const root = path.resolve(path.dirname(fileURLToPath(import.meta.url)), "..");
const errors = [];

const STAMP = "shell-nav-pending-paint-s2-v1";
const mainJs = fs.readFileSync(path.join(root, "apps/explorer-desktop/ui/main.js"), "utf8");
const css = fs.readFileSync(path.join(root, "apps/explorer-desktop/ui/product-premium.css"), "utf8");

for (const needle of [
  STAMP,
  "tryNavPendingActiveShmFastPaint",
  "navPendingPaintPumpTick",
  "markShellNavPendingPaintS2",
  "revealProgressiveNavOsrSurface",
  "shell_active_osr_shm_probe",
  "OSR_NAV_PENDING_PUMP_MS",
]) {
  if (!mainJs.includes(needle)) {
    errors.push(`main.js: ${needle}`);
  }
}

if (!mainJs.includes("OSR_NAV_PENDING_PUMP_MS = 16")) {
  errors.push("main.js: OSR_NAV_PENDING_PUMP_MS must be 16");
}

if (!css.includes(`data-shell-nav-pending-paint-s2="${STAMP}"`)) {
  errors.push("product-premium.css: s2 preview tier");
}

if (errors.length) {
  console.error("verify-shell-nav-pending-paint-s2-v1: FAIL");
  for (const e of errors) console.error(`  - ${e}`);
  process.exit(1);
}

console.log(`verify-shell-nav-pending-paint-s2-v1: ok (${STAMP})`);
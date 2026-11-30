#!/usr/bin/env node
/** S1 — progressive nav paint (Chrome algısı): NTP hold + CEF prewarm boot kontratları. */
import fs from "node:fs";
import path from "node:path";
import { fileURLToPath } from "node:url";

const root = path.resolve(path.dirname(fileURLToPath(import.meta.url)), "..");
const errors = [];

const STAMP = "shell-progressive-nav-paint-v1";
const PREWARM = "cpf1-motor-early-cef-prewarm-v1";

const mainJs = fs.readFileSync(path.join(root, "apps/explorer-desktop/ui/main.js"), "utf8");
const css = fs.readFileSync(path.join(root, "apps/explorer-desktop/ui/product-premium.css"), "utf8");

for (const needle of [
  STAMP,
  PREWARM,
  "cpf1-motor-early-cef-prewarm-deferred-v1",
  "prewarmCefAfterFirstWebNavIntent",
  "shellProgressiveNavHoldFrameActive",
  "markShellProgressiveNavPaint",
  "prewarmCefOnNewTabBoot",
  "onNtpSurface",
]) {
  if (!mainJs.includes(needle)) {
    errors.push(`main.js: ${needle}`);
  }
}

if (!css.includes(`data-shell-progressive-nav-hold-frame`)) {
  errors.push("product-premium.css: hold-frame overlay");
}
if (!css.includes(`data-shell-progressive-nav-paint="${STAMP}"`)) {
  errors.push("product-premium.css: progressive nav paint");
}

if (errors.length) {
  console.error("verify-shell-progressive-nav-paint-v1: FAIL");
  for (const e of errors) console.error(`  - ${e}`);
  process.exit(1);
}

console.log(`verify-shell-progressive-nav-paint-v1: ok (${STAMP})`);
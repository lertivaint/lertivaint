#!/usr/bin/env node
/**
 * CEF Standard extract: legacy cef_capi.h or CEF ≥132 include/capi/* layout.
 */
import { existsSync } from "node:fs";
import path from "node:path";

const root = process.env.LERTIVAINT_CEF_ROOT
  ? path.resolve(process.env.LERTIVAINT_CEF_ROOT)
  : path.resolve("third_party/cef");

const legacy = path.join(root, "include/cef_capi.h");
const split = path.join(root, "include/capi/cef_app_capi.h");

if (existsSync(legacy)) {
  console.log(`[cef-capi] OK legacy ${legacy}`);
  process.exit(0);
}
if (existsSync(split)) {
  console.log(`[cef-capi] OK split capi ${split}`);
  process.exit(0);
}

if (process.env.LERTIVAINT_CEF_OPTIONAL === "1") {
  console.warn(`[cef-capi] optional — not installed (${root})`);
  process.exit(0);
}

console.error("[cef-capi] missing headers under", root);
console.error("  expected include/cef_capi.h or include/capi/cef_app_capi.h");
console.error("  run: bash scripts/download-cef-macos.sh");
process.exit(1);
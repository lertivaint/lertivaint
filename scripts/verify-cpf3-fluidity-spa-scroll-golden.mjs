#!/usr/bin/env node
/** CPF-3R-5 — SPA scroll golden URL (CPF-6 golden list ile hizalı). */
import fs from "node:fs";
import path from "node:path";
import { fileURLToPath } from "node:url";

const root = path.resolve(path.dirname(fileURLToPath(import.meta.url)), "..");
const errors = [];

const spa = JSON.parse(
  fs.readFileSync(path.join(root, "testdata/osr/cpf3-fluidity-spa-scroll-golden-v1.json"), "utf8"),
);
const golden = JSON.parse(
  fs.readFileSync(path.join(root, "testdata/web-compat/cpf6-golden-live-urls.json"), "utf8"),
);
if (spa.contract !== "cpf3-fluidity-spa-scroll-golden-v1") {
  errors.push("spa fixture: contract");
}
if (!spa.spa_golden_url?.startsWith("https://")) {
  errors.push("spa fixture: url");
}
const inGolden =
  Array.isArray(golden.urls) && golden.urls.some((u) => u === spa.spa_golden_url);
if (!inGolden) {
  errors.push("spa_golden_url must appear in cpf6-golden-live-urls.json");
}

const lib = fs.readFileSync(
  path.join(root, "apps/explorer-desktop/src-tauri/src/lib.rs"),
  "utf8",
);
if (!lib.includes('CPF3_FLUIDITY_SPA_SCROLL_GOLDEN_CONTRACT')) {
  errors.push("lib.rs: SPA scroll golden contract const");
}

if (errors.length) {
  console.error("verify-cpf3-fluidity-spa-scroll-golden: FAIL");
  for (const e of errors) console.error(`  - ${e}`);
  process.exit(1);
}
console.log(`verify-cpf3-fluidity-spa-scroll-golden: url=${spa.spa_golden_url}`);
console.log("verify-cpf3-fluidity-spa-scroll-golden: ok");
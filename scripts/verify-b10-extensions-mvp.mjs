#!/usr/bin/env node
/**
 * B10 — Extensions MVP: API list, example extension E2E, bad signature reject.
 */
import { existsSync, readFileSync } from "node:fs";
import { execSync } from "node:child_process";

for (const p of [
  "docs/EXTENSIONS_MVP100.md",
  "docs/EXTENSIONS_PRODUCT_B10.md",
  "extensions/builtin/mvp-smoke/manifest.json",
  "extensions/builtin/mvp-smoke/storage.json",
  "scripts/run-extensions-product-smoke.sh",
  "crates/lertiva-extensions/src/mvp_api.rs",
]) {
  if (!existsSync(p)) {
    console.error(`verify-b10-extensions-mvp: missing ${p}`);
    process.exit(1);
  }
}

const mvpDoc = readFileSync("docs/EXTENSIONS_MVP100.md", "utf8");
for (const api of ["runtime", "storage", "tabs"]) {
  if (!mvpDoc.includes(api)) {
    console.error(`verify-b10-extensions-mvp: EXTENSIONS_MVP100 missing ${api}`);
    process.exit(1);
  }
}

const rust = readFileSync("crates/lertiva-extensions/src/mvp_api.rs", "utf8");
for (const api of ["runtime", "storage.local", "tabs.query"]) {
  if (!rust.includes(api)) {
    console.error(`verify-b10-extensions-mvp: mvp_api missing ${api}`);
    process.exit(1);
  }
}

const manifest = JSON.parse(
  readFileSync("extensions/builtin/mvp-smoke/manifest.json", "utf8"),
);
if (manifest.store !== false) {
  console.error("verify-b10-extensions-mvp: mvp-smoke must be store:false");
  process.exit(1);
}

const tauri = readFileSync("apps/explorer-desktop/src-tauri/src/lib.rs", "utf8");
if (!tauri.includes("set_tabs_query_shell_context")) {
  console.error("verify-b10-extensions-mvp: Tauri must wire shell tabs.query");
  process.exit(1);
}
if (!tauri.includes("active_tabs_query_snapshot")) {
  console.error("verify-b10-extensions-mvp: missing active_tabs_query_snapshot");
  process.exit(1);
}

execSync("bash scripts/run-extensions-product-smoke.sh", { stdio: "inherit" });
execSync("node scripts/verify-e10-extensions.mjs", { stdio: "inherit" });

console.log("verify-b10-extensions-mvp: ok");

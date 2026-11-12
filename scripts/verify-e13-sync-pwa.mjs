#!/usr/bin/env node
import { execSync } from "node:child_process";
import { readFileSync, existsSync } from "node:fs";
import { join } from "node:path";

const root = process.cwd();

function mustExist(rel) {
  const p = join(root, rel);
  if (!existsSync(p)) {
    console.error(`verify-e13-sync-pwa: missing ${rel}`);
    process.exit(1);
  }
  return readFileSync(p, "utf8");
}

for (const f of [
  "apps/explorer-desktop/ui/service-worker.js",
  "apps/explorer-desktop/ui/manifest.webmanifest",
  "docs/SYNC_PWA_PRODUCTION.md",
  "docs/adr/467-e13-sync-pwa.md",
  "crates/lertiva-sync/src/lib.rs",
]) {
  mustExist(f);
}

const html = mustExist("apps/explorer-desktop/ui/index.html");
if (!html.includes("manifest.webmanifest")) {
  console.error("verify-e13-sync-pwa: index.html missing manifest link");
  process.exit(1);
}

const mainJs = mustExist("apps/explorer-desktop/ui/main.js");
if (!mainJs.includes("serviceWorker")) {
  console.error("verify-e13-sync-pwa: main.js missing service worker registration");
  process.exit(1);
}

const doc = mustExist("docs/SYNC_PWA_PRODUCTION.md");
if (!doc.includes("local") || !doc.includes("LERTIVAINT_SYNC_CLOUD")) {
  console.error("verify-e13-sync-pwa: missing privacy local-only docs");
  process.exit(1);
}

const desktop = mustExist("apps/explorer-desktop/src-tauri/src/lib.rs");
if (!desktop.includes("sync_pwa_production_gate")) {
  console.error("verify-e13-sync-pwa: missing Tauri sync_pwa_production_gate");
  process.exit(1);
}

const ws = mustExist("Cargo.toml");
if (!ws.includes("lertiva-sync")) {
  console.error("verify-e13-sync-pwa: workspace missing lertiva-sync");
  process.exit(1);
}

execSync("cargo test -p lertiva-sync -- --nocapture", {
  stdio: "inherit",
  cwd: root,
});

console.log("verify-e13-sync-pwa: ok");

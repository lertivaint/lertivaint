#!/usr/bin/env node
import { execSync } from "node:child_process";
import { readFileSync, existsSync } from "node:fs";
import { join } from "node:path";

const root = process.cwd();

function mustExist(rel) {
  const p = join(root, rel);
  if (!existsSync(p)) {
    console.error(`verify-e12-mobile: missing ${rel}`);
    process.exit(1);
  }
  return readFileSync(p, "utf8");
}

for (const f of [
  "docs/MOBILE_PRODUCTION.md",
  "docs/mobile/DESKTOP_PARITY.md",
  "docs/adr/466-e12-mobile.md",
  "apps/explorer-mobile/README.md",
  "crates/lertiva-mobile/src/lib.rs",
]) {
  mustExist(f);
}

const adr = mustExist("docs/adr/466-e12-mobile.md");
if (!adr.includes("Android")) {
  console.error("verify-e12-mobile: ADR must name Android MVP");
  process.exit(1);
}

const desktop = mustExist("apps/explorer-desktop/src-tauri/src/lib.rs");
if (!desktop.includes("mobile_production_gate")) {
  console.error("verify-e12-mobile: missing Tauri mobile_production_gate");
  process.exit(1);
}

const ws = mustExist("Cargo.toml");
if (!ws.includes("lertiva-mobile")) {
  console.error("verify-e12-mobile: workspace missing lertiva-mobile");
  process.exit(1);
}

execSync("cargo test -p lertiva-mobile -- --nocapture", {
  stdio: "inherit",
  cwd: root,
});

console.log("verify-e12-mobile: ok");

#!/usr/bin/env node
import { createHash } from "node:crypto";
import { execSync } from "node:child_process";
import { readFileSync, existsSync } from "node:fs";
import { join } from "node:path";

const root = process.cwd();

function mustExist(rel) {
  const p = join(root, rel);
  if (!existsSync(p)) {
    console.error(`verify-e10-extensions: missing ${rel}`);
    process.exit(1);
  }
  return readFileSync(p, "utf8");
}

for (const f of [
  "extensions/builtin/policy-list/manifest.json",
  "extensions/builtin/policy-list/rules.json",
  "docs/EXTENSIONS_PRODUCTION.md",
  "docs/adr/464-e10-extensions.md",
  "crates/lertiva-extensions/src/lib.rs",
]) {
  mustExist(f);
}

const manifest = JSON.parse(
  mustExist("extensions/builtin/policy-list/manifest.json"),
);
const rules = readFileSync(
  join(root, "extensions/builtin/policy-list/rules.json"),
);

if (manifest.store !== false) {
  console.error("verify-e10-extensions: manifest must set store:false");
  process.exit(1);
}

const digest = createHash("sha256").update(rules).digest("hex");
if (digest !== manifest.rules_sha256_hex) {
  console.error("verify-e10-extensions: rules_sha256_hex mismatch");
  process.exit(1);
}

const adr = mustExist("docs/adr/464-e10-extensions.md");
if (!adr.includes("enterprise-v1")) {
  console.error("verify-e10-extensions: ADR missing enterprise-v1 decision");
  process.exit(1);
}

const desktop = mustExist("apps/explorer-desktop/src-tauri/src/lib.rs");
if (!desktop.includes("extensions_production_gate")) {
  console.error("verify-e10-extensions: missing Tauri extensions_production_gate");
  process.exit(1);
}

const ws = mustExist("Cargo.toml");
if (!ws.includes("lertiva-extensions")) {
  console.error("verify-e10-extensions: workspace missing lertiva-extensions");
  process.exit(1);
}

execSync("cargo test -p lertiva-extensions -- --nocapture", {
  stdio: "inherit",
  cwd: root,
});

console.log("verify-e10-extensions: ok");

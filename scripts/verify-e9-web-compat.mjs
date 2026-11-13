#!/usr/bin/env node
import { execSync } from "node:child_process";
import { readFileSync, existsSync } from "node:fs";
import { join } from "node:path";

const root = process.cwd();
const MIN = 50;

function mustExist(rel) {
  const p = join(root, rel);
  if (!existsSync(p)) {
    console.error(`verify-e9-web-compat: missing ${rel}`);
    process.exit(1);
  }
  return readFileSync(p, "utf8");
}

for (const f of [
  "testdata/web-compat/fixtures.json",
  "docs/WEB_COMPAT_PRODUCTION.md",
  "docs/adr/463-e9-web-compat.md",
  ".github/workflows/web-compat.yml",
  "crates/lertiva-core/src/web_compat.rs",
]) {
  mustExist(f);
}

const fixtures = JSON.parse(mustExist("testdata/web-compat/fixtures.json"));
if (!Array.isArray(fixtures) || fixtures.length < MIN) {
  console.error(`verify-e9-web-compat: need >= ${MIN} fixtures, got ${fixtures?.length ?? 0}`);
  process.exit(1);
}

const prod = mustExist("docs/WEB_COMPAT_PRODUCTION.md");
if (!prod.includes("Release blocker")) {
  console.error("verify-e9-web-compat: WEB_COMPAT_PRODUCTION.md missing release blocker section");
  process.exit(1);
}

const desktop = mustExist("apps/explorer-desktop/src-tauri/src/lib.rs");
if (!desktop.includes("web_compat_production_gate")) {
  console.error("verify-e9-web-compat: missing Tauri web_compat_production_gate");
  process.exit(1);
}

execSync("cargo test -p lertiva-core web_compat:: -- --nocapture", {
  stdio: "inherit",
  cwd: root,
});

console.log("verify-e9-web-compat: ok");

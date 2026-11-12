#!/usr/bin/env node
import { execSync } from "node:child_process";
import { readFileSync, existsSync } from "node:fs";
import { join } from "node:path";

const root = process.cwd();

function mustExist(rel) {
  const p = join(root, rel);
  if (!existsSync(p)) {
    console.error(`verify-e8-sdl: missing ${rel}`);
    process.exit(1);
  }
  return readFileSync(p, "utf8");
}

for (const f of [
  "docs/SDL_PRODUCTION.md",
  "docs/threat-models/MAJOR_RELEASE_REVIEW.md",
  "docs/adr/462-e8-sdl.md",
  ".github/workflows/codeql.yml",
  "crates/lertiva-core/src/sdl.rs",
]) {
  mustExist(f);
}

const rustYml = mustExist(".github/workflows/rust.yml");
if (rustYml.includes("cargo audit || true")) {
  console.error("verify-e8-sdl: rust.yml must fail-closed on cargo audit");
  process.exit(1);
}
if (!rustYml.includes("cargo deny check")) {
  console.error("verify-e8-sdl: rust.yml missing cargo deny");
  process.exit(1);
}

const codeql = mustExist(".github/workflows/codeql.yml");
for (const lang of ["rust", "javascript"]) {
  if (!codeql.includes(lang)) {
    console.error(`verify-e8-sdl: codeql.yml missing language ${lang}`);
    process.exit(1);
  }
}

const bounty = mustExist("docs/BUG_BOUNTY.md");
if (!bounty.includes("## Triage SLA") || !bounty.includes("72")) {
  console.error("verify-e8-sdl: BUG_BOUNTY.md missing triage SLA section");
  process.exit(1);
}

const desktop = mustExist("apps/explorer-desktop/src-tauri/src/lib.rs");
if (!desktop.includes("sdl_production_gate")) {
  console.error("verify-e8-sdl: missing Tauri sdl_production_gate");
  process.exit(1);
}

execSync("cargo test -p lertiva-core sdl:: -- --nocapture", {
  stdio: "inherit",
  cwd: root,
});

console.log("verify-e8-sdl: ok");
